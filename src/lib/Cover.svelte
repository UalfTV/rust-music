<script>
  import { cover, hue } from './utils.js';
  import { findCover } from './covers.js';
  let { track, size = '100%' } = $props();
  let found = $state(null);
  let broken = $state(false);
  let src = $derived(cover(track) || found);

  $effect(() => {
    const uri = track.uri;
    found = null;
    broken = false;
    if (!cover(track)) findCover(uri).then((url) => { if (track.uri === uri) found = url; });
  });
</script>

<div class="cover" style:width={size} style:--h={hue(track)}>
  {#if src && !broken}<img {src} alt="" loading="lazy" onerror={() => (broken = true)} />{:else}<span>♪</span>{/if}
</div>

<style>
  .cover { aspect-ratio: 1; flex-shrink: 0; border-radius: var(--cover-radius, 10px); overflow: hidden; display: grid; place-items: center; container-type: size;
    background: linear-gradient(135deg, hsl(var(--h) 55% 42%), hsl(calc(var(--h) + 50) 60% 18%)); }
  img { width: 100%; height: 100%; object-fit: cover; }
  span { font-size: 40cqw; color: #fff9; }
</style>
