<script>
  import { onMount } from 'svelte';
  import { invoke } from '@tauri-apps/api/core';
  import Sidebar from './lib/Sidebar.svelte';
  import TopBar from './lib/TopBar.svelte';
  import TrackGrid from './lib/TrackGrid.svelte';
  import PlayerBar from './lib/PlayerBar.svelte';
  import LyricsView from './lib/LyricsView.svelte';
  import { getLyrics, nextVersion } from './lib/lyrics.js';
  import { buildMix } from './lib/mix.js';
  import Settings from './lib/Settings.svelte';
  import Playlists from './lib/Playlists.svelte';
  import AddToPlaylist from './lib/AddToPlaylist.svelte';
  import { load, save } from './lib/storage.js';
  import { hue } from './lib/utils.js';
  import Queue from './lib/Queue.svelte';
  import Backdrop from './lib/Backdrop.svelte';
  import Stats from './lib/Stats.svelte';
  import { themes } from './lib/themes.js';
  import Home from './lib/Home.svelte';
  import { toggleWallpaper, sendState, onHello, closeWithMain } from './lib/wallpaper.js';

  let page = $state('home');
  let token = $state(null);
  let tracks = $state.raw([]);
  let queue = $state.raw([]); // lista elegida
  let order = $state.raw([]); // orden real de reproducción
  let favs = $state.raw(load('favs', []));
  let shuffle = $state(load('shuffle', false));
  let repeat = $state(load('repeat', 'off'));
  let showQueue = $state(false);
  let history = $state.raw(load('searches', []));
  let playlists = $state.raw(load('playlists', []));
  let openList = $state(null);
  let adding = $state.raw(null);
  let look = $state.raw({ scale: 1, card: 175, radius: 10, effects: true, early: 2, theme: 'green', black: false, bg: 'cover', ...load('look', {}) });
  let accent = $derived((themes[look.theme] ?? themes.green).accent);
  let stats = $state.raw(load('stats', {}));
  let counted = false;
  let sleepAt = $state(0);
  let sleepLeft = $state(0); // minutos
  let wallpaper = $state(false);
  let hello = $state(0); // sube cuando el fondo pide el estado

  async function switchWallpaper() {
    try { wallpaper = await toggleWallpaper(() => (wallpaper = false)); }
    catch (e) { error = 'No se pudo abrir el fondo de pantalla: ' + (e.message ?? e); }
  }

  $effect(() => {
    hello;
    if (!wallpaper) return;
    const offset = load('offsets', {})[currentTrack?.uri] ?? 0;
    sendState({ track: currentTrack, lyrics, elapsed, playing, offset }).catch(console.warn);
  });
  $effect(() => { save('look', look); });
  let position = $derived(order.findIndex((t) => t.uri === currentTrack?.uri));
  let upNext = $derived(position < 0 ? [] : order.slice(position + 1));
  let liked = $derived(favs.some((t) => t.uri === currentTrack?.uri));
  let query = $state('');
  let currentTrack = $state.raw(null);
  let playing = $state(false);
  let lyrics = $state.raw(null);
  let loading = $state(false);
  let error = $state(null);
  let elapsed = $state(0);
  let recents = $state.raw(load('recents', []));

  // El tiempo se calcula con el reloj, así no se atrasa la letra
  let base = 0;
  let startedAt = 0;
  let timer = null;

  onMount(() => {
    restartSoloist();
    const listeners = [onHello(() => hello++), closeWithMain()];
    listeners.forEach((l) => l.catch(console.warn));
    return () => {
      stopClock();
      listeners.forEach((l) => l.then((stop) => stop()).catch(() => {}));
    };
  });

  async function restartSoloist() {
    try { error = null; await invoke('start_soloist'); }
    catch (e) { error = 'No se pudo iniciar Soloist: ' + String(e); }
  }

  async function login() {
    try { error = null; token = await invoke('login_spotify'); }
    catch (e) { error = String(e); }
  }

  async function search() {
    if (!query.trim()) { error = 'Escribí algo para buscar.'; return; }
    if (!token) { error = 'Conectá tu cuenta de Spotify primero.'; return; }
    loading = true; error = null; page = 'home';
    remember(query.trim());
    try {
      tracks = await invoke('search_tracks', { query: query.trim() });
      if (tracks.length === 0) error = 'No se encontraron resultados.';
    } catch (e) { error = 'Error: ' + String(e); }
    loading = false;
  }

  function count(track) {
    stats = { ...stats, [track.uri]: { track, count: (stats[track.uri]?.count ?? 0) + 1 } };
    save('stats', stats);
  }

  function cycleSleep() {
    const options = [0, 15, 30, 60];
    const current = options.find((m) => m >= sleepLeft) ?? 0;
    const next = options[(options.indexOf(current) + 1) % options.length];
    sleepLeft = next;
    sleepAt = next ? Date.now() + next * 60000 : 0;
  }

  $effect(() => {
    if (!sleepAt) return;
    const id = setInterval(() => {
      sleepLeft = Math.max(0, Math.ceil((sleepAt - Date.now()) / 60000));
      if (!sleepLeft) {
        sleepAt = 0;
        if (playing) togglePlay();
      }
    }, 1000);
    return () => clearInterval(id);
  });

  function moveInList(id, from, to) {
    changeList(id, (p) => {
      const list = [...p.tracks];
      list.splice(to, 0, ...list.splice(from, 1));
      return { tracks: list };
    });
  }

  function startClock() {
    stopClock();
    startedAt = performance.now();
    timer = setInterval(() => {
      const total = currentTrack.duration_ms / 1000;
      elapsed = Math.min(base + (performance.now() - startedAt) / 1000, total);
      if (!counted && elapsed >= Math.min(30, total / 2)) {
        counted = true;
        count(currentTrack);
      }
      // Se adelanta para que Soloist no alcance a arrancar un tema por su cuenta
      if (elapsed >= total - look.early) {
        stopClock();
        if (repeat === 'one') play(currentTrack, queue);
        else if (!skip(1)) finish();
      }
    }, 200);
  }

  // Se terminó la cola: frenar el motor para que no siga solo
  async function finish() {
    playing = false;
    base = elapsed = 0;
    try { await invoke('soloist_command', { command: 'pause' }); }
    catch (e) { error = 'Soloist: ' + String(e); }
  }

  function stopClock() {
    clearInterval(timer);
    timer = null;
  }

  async function loadLyrics(track) {
    lyrics = null;
    let result;
    try { result = await getLyrics(track); }
    catch (e) { result = { type: 'error', message: 'No se pudo cargar la letra: ' + e.message }; }
    if (currentTrack?.uri === track.uri) lyrics = result;
  }

  function setHistory(list) {
    history = list;
    save('searches', list);
  }
  function remember(text) {
    setHistory([text, ...history.filter((h) => h.toLowerCase() !== text.toLowerCase())].slice(0, 12));
  }

  function setPlaylists(list) {
    playlists = list;
    save('playlists', list);
  }
  function createList(name, items = [], mix = false) {
    const id = crypto.randomUUID();
    setPlaylists([...playlists, { id, name, mix, tracks: items }]);
    return id;
  }
  const changeList = (id, change) => setPlaylists(playlists.map((p) => (p.id === id ? { ...p, ...change(p) } : p)));
  const addToList = (id, track) => changeList(id, (p) => ({ tracks: [...p.tracks.filter((t) => t.uri !== track.uri), track] }));
  const removeFromList = (id, track) => changeList(id, (p) => ({ tracks: p.tracks.filter((t) => t.uri !== track.uri) }));
  const renameList = (id, name) => name.trim() && changeList(id, () => ({ name: name.trim() }));
  const deleteList = (id) => setPlaylists(playlists.filter((p) => p.id !== id));
  function saveMix() {
    const when = new Date().toLocaleString('es-AR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' });
    createList(`Mix ${when}`, order, true);
  }

  async function otherVersion() {
    const track = currentTrack;
    try {
      const result = await nextVersion(track, lyrics?.id);
      if (!result) error = 'LRCLIB no tiene otra versión de esta letra.';
      else if (currentTrack?.uri === track.uri) lyrics = result;
    } catch (e) { error = e.message; }
  }

  function startMix() {
    const mix = buildMix([favs, recents, tracks]);
    if (!mix.length) { error = 'Buscá o guardá algunos temas para armar el mix.'; return; }
    showQueue = true;
    order = queue = mix;
    play(mix[0], mix);
  }

  async function play(track, list = tracks) {
    stopClock();
    if (list !== queue || !order.some((t) => t.uri === track.uri)) {
      queue = list;
      order = makeOrder(list, track);
    }
    currentTrack = track;
    playing = true;
    base = elapsed = 0;
    counted = false;
    error = null;
    loadLyrics(track);
    // Al elegir un reciente no se reordena la lista que se está recorriendo
    recents = [track, ...recents.filter((t) => t.uri !== track.uri)].slice(0, 15);
    save('recents', recents);
    try {
      await invoke('soloist_command', { command: 'play', payload: track.uri });
      if (currentTrack.uri === track.uri) startClock();
    } catch (e) {
      playing = false;
      error = 'Soloist: ' + String(e);
    }
  }

  function makeOrder(list, first) {
    if (!shuffle) return list;
    const rest = list.filter((t) => t.uri !== first.uri);
    for (let i = rest.length - 1; i > 0; i--) {
      const j = Math.floor(Math.random() * (i + 1));
      [rest[i], rest[j]] = [rest[j], rest[i]];
    }
    return [first, ...rest];
  }

  function skip(step) {
    if (position < 0) return false;
    let next = order[position + step];
    if (!next && repeat === 'all') next = order.at(step > 0 ? 0 : -1);
    if (next) play(next, queue);
    return !!next;
  }

  // Como en cualquier reproductor: pasados 3 s, "anterior" reinicia el tema
  function previous() {
    if (elapsed > 3 || !skip(-1)) play(currentTrack, queue);
  }

  function toggleFav(track) {
    favs = favs.some((t) => t.uri === track.uri) ? favs.filter((t) => t.uri !== track.uri) : [track, ...favs];
    save('favs', favs);
  }

  function toggleShuffle() {
    shuffle = !shuffle;
    save('shuffle', shuffle);
    if (currentTrack) order = makeOrder(queue, currentTrack);
  }

  function cycleRepeat() {
    repeat = { off: 'all', all: 'one', one: 'off' }[repeat] ?? 'off';
    save('repeat', repeat);
  }

  async function togglePlay() {
    if (!currentTrack) return;
    const resume = !playing;
    try {
      await invoke('soloist_command', { command: resume ? 'play' : 'pause' });
      playing = resume;
      if (resume) startClock();
      else { base = elapsed; stopClock(); }
    } catch (e) { error = 'Soloist: ' + String(e); }
  }

  function onKey(e) {
    if (e.key === 'Escape') showQueue = false;
    if (adding || document.querySelector('dialog[open]')) return;
    if (e.ctrlKey || e.metaKey || e.altKey || e.target.closest('input, textarea')) return;
    if (e.code === 'Space') {
      if (e.target.closest('button')) return;
      e.preventDefault();
      togglePlay();
    } else if (currentTrack) {
      const key = e.key.toLowerCase();
      if (key === 'n') skip(1);
      else if (key === 'p') previous();
      else if (key === 'l') page = page === 'lyrics' ? 'home' : 'lyrics';
      else if (key === 'f') toggleFav(currentTrack);
    }
  }
</script>

<svelte:window onkeydown={onKey} />

<div class="app" style:--h={currentTrack ? hue(currentTrack) : 155} style:zoom={look.scale} style:height="{100 / look.scale}vh" style:--card="{look.card}px" style:--cover-radius="{look.radius}px" style:--accent={accent} style:--bg-base={look.black ? '#000' : '#08090c'}>
  {#if look.bg === 'colors'}<div class={['aurora', { live: playing }]} aria-hidden="true"><i></i><i></i></div>{/if}
  {#if look.bg === 'cover' && currentTrack}<div class="wallpaper"><Backdrop track={currentTrack} moving={playing} /></div>{/if}
  <Sidebar bind:page={() => page, (p) => { if (p === 'home' && page === 'home') tracks = []; page = p; }} {recents} onPlay={(t) => play(t, recents)} onMix={startMix} {wallpaper} onWallpaper={switchWallpaper} />
  <main>
    <TopBar bind:query bind:token onLogin={login} onSearch={search} {loading} {history} onForget={(h) => setHistory(history.filter((x) => x !== h))} onClear={() => setHistory([])} />
    {#if error}
      <div class="error" role="alert">
        <span>⚠️ {error}</span>
        {#if error.includes('Soloist')}<button onclick={restartSoloist}>Reiniciar motor</button>{/if}
      </div>
    {/if}
    <div class="content">
      {#key page}<div class="page">
      {#if page === 'lyrics'}
        <LyricsView {lyrics} {elapsed} {currentTrack} {playing} effects={look.effects} background={look.bg} onToggle={togglePlay} onVersion={otherVersion} onRetry={() => loadLyrics(currentTrack)} />
      {:else if page === 'stats'}
        <Stats {stats} onPlay={play} onReset={() => { stats = {}; save('stats', stats); }} />
      {:else if page === 'settings'}
        <Settings bind:look />
      {:else if page === 'lists'}
        <Playlists {playlists} bind:openId={openList} onCreate={createList} onRename={renameList} onDelete={deleteList} onRemove={removeFromList} onPlay={play} onMove={moveInList} />
      {:else if page === 'favs'}
        <TrackGrid tracks={favs} library {favs} onFav={toggleFav} onAdd={(t) => (adding = t)} {currentTrack} {playing} onPlay={(t) => play(t, favs)} />
      {:else if !tracks.length && !loading}
        <Home {recents} {favs} {stats} onPlay={play} onMix={startMix} connected={!!token} />
      {:else}
        <TrackGrid {tracks} {currentTrack} {playing} onPlay={(t) => play(t)} isConnected={!!token} {loading} {favs} onFav={toggleFav} onAdd={(t) => (adding = t)} />
      {/if}
      </div>{/key}
    </div>
  </main>
  <PlayerBar
    {currentTrack} {playing} {elapsed}
    onToggle={togglePlay}
    onNext={() => skip(1)}
    onPrev={previous}
    {liked} onFav={toggleFav} {shuffle} {repeat} onShuffle={toggleShuffle} onRepeat={cycleRepeat}
    onQueue={() => (showQueue = !showQueue)}
    onAdd={(t) => (adding = t)}
    onShowLyrics={() => (page = 'lyrics')}
    {sleepLeft} onSleep={cycleSleep}
  />
  {#if adding}
    <AddToPlaylist track={adding} {playlists} onAdd={addToList} onCreate={createList} onClose={() => (adding = null)} />
  {/if}
  {#if showQueue}
    <Queue current={currentTrack} next={upNext} onPlay={(t) => play(t, queue)} onClose={() => (showQueue = false)} onSave={saveMix} />
  {/if}
</div>

<style>
  .app { isolation: isolate; display: grid; grid-template-columns: 240px minmax(0, 1fr); grid-template-rows: minmax(0, 1fr) 112px; background: radial-gradient(ellipse at 60% -10%, hsl(var(--h) 60% 22% / 0.7), transparent 55%), var(--bg-base); transition: background 0.6s; }
  .wallpaper { position: fixed; inset: 0; z-index: -1; opacity: 0.45; }
  .aurora { position: fixed; inset: 0; z-index: -1; pointer-events: none; overflow: hidden; }
  .aurora i { position: absolute; width: 55vw; height: 55vw; border-radius: 50%; background: radial-gradient(circle, hsl(var(--h) 80% 55% / 0.16), transparent 65%); top: -25vw; left: 20vw; animation: drift 18s ease-in-out infinite alternate paused; }
  .aurora i:last-child { background: radial-gradient(circle, hsl(calc(var(--h) + 90) 80% 55% / 0.12), transparent 65%); top: 30vh; left: 55vw; animation-duration: 26s; }
  .aurora.live i { animation-play-state: running; }
  @keyframes drift { to { transform: translate(-18vw, 14vh) scale(1.25); } }
  main { grid-column: 2; grid-row: 1; display: flex; flex-direction: column; min-height: 0; }
  .page { height: 100%; animation: page-in 0.35s ease-out both; }
  @keyframes page-in { from { opacity: 0; translate: 0 12px; } }
  .content { flex: 1; min-height: 0; overflow-y: auto; padding: 8px 32px 24px; }
  .error { margin: 0 32px 12px; display: flex; justify-content: space-between; align-items: center; gap: 12px; padding: 12px 16px; border-radius: 8px; border: 1px solid #f55; background: #f332; color: #f99; font-weight: 600; }
  .error button { background: #f44; color: #fff; border-radius: 6px; padding: 6px 12px; white-space: nowrap; }
</style>
