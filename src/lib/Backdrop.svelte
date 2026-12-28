<script>
  // Fondo animado hecho con la tapa del disco
  import { cover, hue } from './utils.js';
  import { findCover } from './covers.js';
  let { track, moving = true } = $props();
  let url = $state(null);

  $effect(() => {
    const uri = track.uri;
    const own = cover(track);
    url = own;
    if (!own) findCover(uri).then((found) => { if (track.uri === uri) url = found; });
  });
</script>

<div class={['backdrop', { moving }]} style:--h={hue(track)} aria-hidden="true">
  {#if url}
    {#key url}
      <div class="layers">
        <img src={url} alt="" /><img src={url} alt="" /><img src={url} alt="" />
      </div>
    {/key}
  {/if}
</div>

<style>
  .backdrop { position: absolute; inset: 0; z-index: -1; overflow: hidden; pointer-events: none;
    background: linear-gradient(135deg, hsl(var(--h) 60% 28%), hsl(calc(var(--h) + 80) 55% 12%)); }
  .backdrop::after { content: ''; position: absolute; inset: 0; background: #05060a80; }
  .layers { position: absolute; inset: 0; animation: appear 1.2s both; }
  /* Imagen chica y ampliada: el desenfoque cuesta mucho menos */
  img { position: absolute; width: 30vmax; height: 30vmax; object-fit: cover; border-radius: 50%; filter: blur(2.5vmax) saturate(1.7); animation: orbit 40s linear infinite paused; }
  img:nth-child(1) { left: calc(50% - 15vmax); top: calc(50% - 15vmax); scale: 4; border-radius: 0; }
  img:nth-child(2) { left: -5vmax; top: -5vmax; scale: 2.2; animation-duration: 29s; animation-direction: reverse; }
  img:nth-child(3) { right: -5vmax; bottom: -8vmax; scale: 1.8; animation-duration: 21s; }
  .moving img { animation-play-state: running; }
  @keyframes orbit {
    from { transform: rotate(0) translate(2vmax) rotate(0); }
    to { transform: rotate(1turn) translate(2vmax) rotate(0.001deg); }
  }
  @keyframes appear { from { opacity: 0; } }
</style>
