<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  import Backdrop from './Backdrop.svelte';
  import ShareCard from './ShareCard.svelte';
  import { hue } from './utils.js';
  import { load, save } from './storage.js';
  let { lyrics, elapsed, currentTrack, onRetry, onVersion, playing, effects, background, onToggle } = $props();

  const fonts = [['Moderna', 'var(--display)'], ['Clásica', "'Fraunces', serif"], ['Limpia', 'var(--body)']];
  const prefs = { font: 0, size: 34, center: false, ...load('lyricsPrefs', {}) };
  let font = $state(prefs.font);
  let size = $state(prefs.size);
  let center = $state(prefs.center);
  let full = $state(false);
  let idle = $state(false);
  let sharing = $state(false);
  let box = $state();
  const offsets = load('offsets', {});
  let offset = $state(0);
  let clock = $state(0);
  let userUntil = 0; // mientras el usuario hace scroll, no lo movemos
  let idleTimer;

  function shift(value) {
    offset = value;
    offsets[currentTrack.uri] = value;
    save('offsets', offsets);
    userUntil = 0;
  }

  $effect(() => { offset = offsets[currentTrack?.uri] ?? 0; });
  $effect(() => { save('lyricsPrefs', { font, size, center }); });

  // Reloj cuadro a cuadro para que la letra avance sin saltos
  $effect(() => {
    const anchor = elapsed;
    const at = performance.now();
    clock = anchor;
    if (!playing) return;
    let frame = requestAnimationFrame(function tick(t) {
      clock = anchor + Math.min(Math.max(t - at, 0) / 1000, 0.4);
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });

  let now = $derived(clock + offset);
  let active = $derived(lyrics?.type === 'synced' ? lyrics.lines.findLastIndex((l) => l.time <= now) : -1);
  let intro = $derived(lyrics?.type === 'synced' && active < 0 ? Math.ceil(lyrics.lines[0]?.time - now) : 0);
  let progress = $derived.by(() => {
    if (active < 0) return 0;
    const start = lyrics.lines[active].time;
    const end = lyrics.lines[active + 1]?.time ?? start + 5;
    return Math.min(1, ((now - start) / Math.max(end - start, 0.1)) * 1.15);
  });

  // Reparte el tiempo de la línea entre las palabras según su largo (es una estimación)
  function words(text) {
    const list = (text || '♪').split(/\s+/);
    const total = list.reduce((n, w) => n + w.length + 1, 0);
    let used = 0;
    return list.map((word) => {
      const from = used / total;
      used += word.length + 1;
      return { word, from, span: (word.length + 1) / total };
    });
  }
  const fill = (w) => Math.round(Math.max(0, Math.min(1, (progress - w.from) / w.span)) * 100);

  // Desplazamiento suave con inercia
  $effect(() => {
    const index = Math.max(active, 0);
    full; size; font; center;
    if (!box || lyrics?.type !== 'synced') return;
    let position = box.scrollTop;
    let last = performance.now();
    let frame = requestAnimationFrame(function glide(t) {
      const el = box.querySelector(`[data-i="${index}"]`);
      const step = Math.min(Math.max(t - last, 0) / 1000, 0.05);
      last = t;
      if (el && performance.now() > userUntil) {
        const max = box.scrollHeight - box.clientHeight;
        const target = Math.max(0, Math.min(max, el.offsetTop - (box.clientHeight - el.offsetHeight) / 2));
        position += (target - position) * (1 - Math.exp(-step * 6));
        box.scrollTop = position;
        if (Math.abs(target - position) < 0.5) return;
      } else {
        position = box.scrollTop;
      }
      frame = requestAnimationFrame(glide);
    });
    return () => cancelAnimationFrame(frame);
  });

  const hold = () => (userUntil = performance.now() + 3500);

  function wake() {
    idle = false;
    clearTimeout(idleTimer);
    if (full) idleTimer = setTimeout(() => (idle = true), 3000);
  }
  function toggleFull() { full = !full; wake(); }
  $effect(() => () => clearTimeout(idleTimer));
</script>

<svelte:window onkeydown={(e) => { if (e.key === 'Escape' && !sharing) full = false; wake(); }} />

{#if !currentTrack}
  <p class="msg">Poné un tema para ver la letra.</p>
{:else}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <section class={{ full, idle: full && idle }} style:--h={hue(currentTrack)} onpointermove={wake}>
    {#if background === 'cover'}<Backdrop track={currentTrack} moving={playing} />{/if}
    <header>
      <Cover track={currentTrack} size="64px" />
      <div class="title"><h2>{currentTrack.name}</h2><span>{currentTrack.artists}</span></div>
      <div class="tools">
        <button class="chip" onclick={() => (font = (font + 1) % fonts.length)} title="Cambiar tipografía">Aa {fonts[font]?.[0]}</button>
        <button class="chip" onclick={() => (size = Math.max(22, size - 4))} aria-label="Letra más chica">A−</button>
        <button class="chip" onclick={() => (size = Math.min(62, size + 4))} aria-label="Letra más grande">A+</button>
        <button class="chip" onclick={() => (center = !center)}>{center ? 'Centrada' : 'Izquierda'}</button>
        {#if lyrics?.type === 'synced'}
          <button class="chip" onclick={() => shift(offset - 0.5)} title="Atrasar letra">−0,5 s</button>
          <button class="chip" onclick={() => shift(offset + 0.5)} title="Adelantar letra">+0,5 s</button>
        {/if}
        {#if lyrics && lyrics.type !== 'error'}<button class="chip" onclick={onVersion} title="¿Letra equivocada o desfasada?">Otra versión</button>{/if}
        {#if lyrics?.type === 'synced' || lyrics?.type === 'plain'}<button class="chip" onclick={() => { full = false; sharing = true; }}>Tarjeta</button>{/if}
        <button class="chip" onclick={toggleFull} aria-label={full ? 'Salir de pantalla completa' : 'Pantalla completa'}><Icon name={full ? 'close' : 'expand'} size={16} /></button>
      </div>
    </header>

    <div class="body">
      {#if full}
        <button class="stage" onclick={onToggle} aria-label={playing ? 'Pausar' : 'Reproducir'}>
          <div class={['disc', { vinyl: effects, spin: effects && playing }]}><Cover track={currentTrack} /></div>
          <strong>{currentTrack.name}</strong>
          <span>{currentTrack.artists}</span>
        </button>
      {/if}
      <div class={['scroll', { center }]} bind:this={box} onwheel={hold} ontouchmove={hold} style:font-family={fonts[font]?.[1]} style:--size="{size}px">
        {#if !lyrics}
          <p class="msg">Buscando la letra…</p>
        {:else if lyrics.type === 'synced'}
          {#if intro > 3}<p class="intro">● ● ● <small>{intro} s</small></p>{/if}
          {#each lyrics.lines as line, i}
            <button class={['line', { now: i === active, past: i < active }]} style:--d={Math.min(Math.abs(i - Math.max(active, 0)), 4)} data-i={i} title="Sincronizar: esta línea suena ahora" onclick={() => shift(line.time - elapsed)}>
              {#if i === active}
                {#each words(line.text) as w}<span class="word" style:--p="{fill(w)}%">{w.word}</span>{' '}{/each}
              {:else}{line.text || '♪'}{/if}
            </button>
          {/each}
        {:else if lyrics.type === 'plain'}
          <p class="plain">{lyrics.text}</p>
        {:else if lyrics.type === 'instrumental'}
          <p class="msg">Tema instrumental ♪</p>
        {:else if lyrics.type === 'none'}
          <p class="msg">LRCLIB no tiene la letra de este tema.</p>
        {:else}
          <div class="msg"><p>{lyrics.message}</p><button class="chip" onclick={onRetry}>Reintentar</button></div>
        {/if}
      </div>
    </div>
  </section>
  {#if sharing}
    <ShareCard track={currentTrack} {lyrics} start={Math.max(active, 0)} onClose={() => (sharing = false)} />
  {/if}
{/if}

<style>
  section { position: relative; isolation: isolate; height: 100%; display: flex; flex-direction: column; border-radius: 24px; overflow: hidden; border: 1px solid var(--line);
    background: radial-gradient(circle at 15% 0%, hsl(var(--h) 65% 38%), transparent 60%), radial-gradient(circle at 100% 100%, hsl(calc(var(--h) + 70) 60% 28%), transparent 55%), hsl(var(--h) 35% 9%); }
  section.full { position: fixed; inset: 0; z-index: 10; border-radius: 0; border: 0; }
  header { flex-shrink: 0; display: flex; align-items: center; flex-wrap: wrap; gap: 14px; padding: 18px 24px; transition: opacity 0.5s; }
  .idle { cursor: none; }
  .idle header { opacity: 0; }
  .title { flex: 1; min-width: 160px; }
  .title span { color: #fffa; }
  .tools { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { display: flex; align-items: center; min-height: 32px; padding: 4px 12px; border-radius: 999px; background: #0005; font-size: 12px; font-weight: 600; white-space: nowrap; }
  .chip:hover { background: #0008; }
  .body { flex: 1; display: flex; min-height: 0; }
  .stage { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 6px; width: 36vw; flex-shrink: 0; padding: 0 0 6vh 4vw; text-align: center; }
  .stage strong { font: 800 26px var(--display); margin-top: 22px; }
  .stage span { color: #fffb; }
  .disc { width: min(28vw, 52vh); --cover-radius: 24px; filter: drop-shadow(0 30px 50px #0009); }
  .disc.vinyl { --cover-radius: 50%; border-radius: 50%; padding: 18px; background: repeating-radial-gradient(#111 0 3px, #1c1c1c 4px 5px); animation: spin 14s linear infinite paused; }
  .disc.spin { animation-play-state: running; }
  .scroll { position: relative; flex: 1; min-width: 0; overflow-y: auto; padding: 25vh 32px 45vh; scrollbar-width: none; mask-image: linear-gradient(transparent, #000 18%, #000 78%, transparent); }
  .full .scroll { padding-inline: max(32px, 4vw); }
  .line { display: block; width: 100%; text-align: left; font-family: inherit; font-size: var(--size); font-weight: 800; line-height: 1.25; letter-spacing: -0.02em; margin-bottom: 0.65em; color: #fff; text-wrap: balance;
    opacity: calc(0.55 - var(--d) * 0.07); filter: blur(calc(var(--d) * 0.5px)); transform-origin: left; scale: 0.94;
    transition: opacity 0.6s, filter 0.6s, scale 0.6s cubic-bezier(0.2, 0.8, 0.2, 1); }
  .line:hover { opacity: 0.9; filter: none; }
  .now { opacity: 1; filter: none; scale: 1; text-shadow: none; }
  .center .line { text-align: center; transform-origin: center; }
  .word { background: linear-gradient(90deg, #fff var(--p), #fff5 var(--p)); background-clip: text; -webkit-background-clip: text; color: transparent; }
  .intro { font-size: 24px; color: #fffa; animation: blink 1s ease-in-out infinite alternate; }
  .center .intro, .center .plain { text-align: center; }
  .plain { white-space: pre-wrap; font-size: calc(var(--size) * 0.65); font-weight: 600; line-height: 1.8; margin: 0; }
  .msg { text-align: center; color: #fffb; margin-top: 48px; }
  .msg button { margin: auto; }
  @keyframes spin { to { rotate: 1turn; } }
  @keyframes blink { to { opacity: 0.35; } }
  @media (max-width: 1000px) { .stage { display: none; } }
</style>
