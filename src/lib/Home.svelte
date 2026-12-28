<script>
  import Shelf from './Shelf.svelte';
  import Icon from './Icon.svelte';
  import Cover from './Cover.svelte';
  import { hue } from './utils.js';
  let { recents, favs, stats, onPlay, onMix, connected } = $props();

  const hour = new Date().getHours();
  const greeting = hour >= 6 && hour < 13 ? 'Buen día' : hour >= 13 && hour < 20 ? 'Buenas tardes' : 'Buenas noches';
  let top = $derived(Object.values(stats).sort((a, b) => b.count - a.count).slice(0, 12).map((e) => e.track));
  let last = $derived(recents[0]);
</script>

<h2>{greeting}</h2>
<p class="sub">{connected ? '¿Qué escuchamos?' : 'Conectá tu cuenta de Spotify para buscar música.'}</p>

{#if last}
  <div class="heroes">
    <button class="hero" style:--h={hue(last)} onclick={() => onPlay(last, recents)}>
      <Cover track={last} size="110px" />
      <span><small>Seguir escuchando</small><strong>{last.name}</strong><em>{last.artists}</em></span>
    </button>
    <button class="hero mix" onclick={onMix}>
      <span class="disc"><Icon name="mix" size={56} /></span>
      <span><small>Hecho con lo tuyo</small><strong>Mix para vos</strong><em>Favoritos y recientes</em></span>
    </button>
  </div>
{/if}

<Shelf title="Escuchado hace poco" items={recents} {onPlay} />
<Shelf title="Tus favoritos" items={favs} {onPlay} />
<Shelf title="Lo que más escuchás" items={top} {onPlay} />

<style>
  h2 { font-size: 44px; font-weight: 800; }
  .sub { margin: 4px 0 20px; color: var(--text-dim); }
  .heroes { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 16px; }
  .hero { display: flex; align-items: center; gap: 18px; min-width: 0; padding: 16px; text-align: left; border-radius: 24px; border: 1px solid var(--line); background: linear-gradient(120deg, hsl(var(--h) 55% 32% / 0.8), hsl(var(--h) 50% 14% / 0.4)); transition: translate 0.25s, border-color 0.25s; }
  .hero:hover { translate: 0 -3px; border-color: #fff4; }
  .mix { background: linear-gradient(120deg, color-mix(in srgb, var(--accent) 45%, transparent), color-mix(in srgb, var(--accent) 8%, transparent)); }
  .disc { display: grid; place-items: center; width: 110px; height: 110px; flex-shrink: 0; border-radius: 50%; background: #0006; color: var(--accent); transition: rotate 0.8s; }
  .mix:hover .disc { rotate: 180deg; }
  .hero > span:last-child { display: flex; flex-direction: column; min-width: 0; }
  small { text-transform: uppercase; letter-spacing: 0.14em; font-size: 10px; color: #fffa; }
  strong { font: 800 26px var(--display); }
  em { font-style: normal; color: #fffb; }
  strong, em { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
