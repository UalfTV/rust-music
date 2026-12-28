<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  import Equalizer from './Equalizer.svelte';
  import { formatTime, hue } from './utils.js';
  let { tracks, currentTrack, playing, onPlay, isConnected, loading, favs, onFav, onAdd, library = false } = $props();

  const hour = new Date().getHours();
  const greeting = hour >= 6 && hour < 13 ? 'Buen día' : hour >= 13 && hour < 20 ? 'Buenas tardes' : 'Buenas noches';
  let top = $derived(library ? null : tracks[0]);
  const isFav = (track) => favs.some((t) => t.uri === track.uri);
</script>

{#if loading}
  <div class="grid">{#each Array(8) as _}<div class="skeleton"></div>{/each}</div>
{:else if !tracks.length}
  <div class="empty">
    <h2>{library ? 'Todavía no hay favoritos' : greeting}</h2>
    <p>{library ? 'Tocá el corazón de un tema para guardarlo acá.' : isConnected ? 'Buscá una canción o un artista y dale play.' : 'Conectá tu cuenta de Spotify para empezar.'}</p>
  </div>
{:else}
  {#if top}
  <button class="hero" style:--h={hue(top)} onclick={() => onPlay(top)}>
    <Cover track={top} size="150px" />
    <span class="meta">
      <small>Mejor resultado</small>
      <strong>{top.name}</strong>
      <span>{top.artists} · {top.album}</span>
    </span>
    <span class="big"><Icon name="play" size={26} /></span>
  </button>
  {/if}

  <h2>{library ? 'Favoritos' : 'Canciones'}</h2>
  <div class="grid">
    {#each tracks as track, i (track.uri)}
      {@const active = currentTrack?.uri === track.uri}
      <div class="cell">
      <button class={['card', { active }]} style:animation-delay="{Math.min(i, 12) * 35}ms" onclick={() => onPlay(track)}>
        <span class="art"><Cover {track} /><span class="badge"><Icon name="play" /></span></span>
        <span class="name">{#if active}<Equalizer {playing} />{/if}<b title={track.name}>{track.name}</b></span>
        <small title={track.artists}>{track.artists}</small>
        <small>{formatTime(track.duration_ms / 1000)}</small>
      </button>
      <button class={['fav', { on: isFav(track) }]} onclick={() => onFav(track)} aria-label="Favorito" aria-pressed={isFav(track)}><Icon name="heart" size={16} /></button>
      <button class="fav add" onclick={() => onAdd(track)} aria-label="Agregar a playlist"><Icon name="plus" size={16} /></button>
      </div>
    {/each}
  </div>
{/if}

<style>
  .hero { display: flex; align-items: center; gap: 24px; width: 100%; text-align: left; padding: 20px; margin-bottom: 28px; border-radius: 24px; border: 1px solid var(--line); background: linear-gradient(120deg, hsl(var(--h) 55% 30% / 0.75), hsl(var(--h) 50% 12% / 0.3)); }
  .meta { display: flex; flex-direction: column; gap: 4px; flex: 1; min-width: 0; }
  .meta small { text-transform: uppercase; letter-spacing: 0.14em; font-size: 11px; color: #fffa; }
  .meta strong { font: 800 clamp(26px, 4vw, 44px)/1.1 var(--display); letter-spacing: -0.03em; }
  .meta strong, .meta > span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .meta > span { color: #fffb; }
  .big, .badge { display: grid; place-items: center; border-radius: 50%; background: var(--accent); color: #04130c; flex-shrink: 0; }
  .big { width: 60px; height: 60px; transition: transform 0.2s; }
  .hero:hover .big { transform: scale(1.1); }
  h2 { margin-bottom: 14px; font-size: 22px; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--card, 175px), 1fr)); gap: 14px; }
  .cell { position: relative; display: grid; min-width: 0; }
  .fav { position: absolute; top: 18px; right: 18px; display: grid; place-items: center; width: 32px; height: 32px; border-radius: 50%; background: #0009; opacity: 0; transition: 0.2s; }
  .cell:hover .fav, .fav:focus-visible, .fav.on { opacity: 1; }
  .add { right: auto; left: 18px; }
  .fav.on { color: var(--accent); }
  .card { display: flex; flex-direction: column; gap: 3px; min-width: 0; padding: 12px; border-radius: 18px; text-align: left; background: var(--surface); transition: background 0.2s, transform 0.2s; animation: in 0.4s both; }
  .card:hover { background: var(--surface-hover); transform: translateY(-4px); }
  .art { display: block; position: relative; margin-bottom: 8px; }
  .badge { position: absolute; right: 8px; bottom: 8px; width: 42px; height: 42px; opacity: 0; translate: 0 8px; transition: 0.2s; }
  .card:hover .badge, .card:focus-visible .badge { opacity: 1; translate: 0 0; }
  .name { display: flex; align-items: center; gap: 6px; min-width: 0; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  small { color: var(--text-dim); font-size: 12px; }
  .active b { color: var(--accent); }
  .skeleton { aspect-ratio: 0.75; border-radius: 18px; background: var(--surface); animation: pulse 1s infinite alternate; }
  .empty { height: 100%; display: grid; place-content: center; text-align: center; color: var(--text-dim); }
  .empty h2 { color: var(--text); font-size: 52px; }
  @keyframes in { from { opacity: 0; transform: translateY(10px); } }
  @keyframes pulse { to { opacity: 0.4; } }
</style>
