<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  let { title, items, onPlay } = $props();
</script>

{#if items.length}
  <h3>{title}</h3>
  <div class="shelf">
    {#each items as track, i (track.uri)}
      <button style:animation-delay="{Math.min(i, 8) * 50}ms" onclick={() => onPlay(track, items)}>
        <span class="art"><Cover {track} /><span class="go"><Icon name="play" /></span></span>
        <b>{track.name}</b><small>{track.artists}</small>
      </button>
    {/each}
  </div>
{/if}

<style>
  h3 { font-size: 20px; margin: 28px 0 12px; }
  .shelf { display: grid; grid-auto-flow: column; grid-auto-columns: var(--card, 175px); gap: 16px; overflow-x: auto; padding: 6px 2px 14px; scroll-snap-type: x proximity; }
  button { display: flex; flex-direction: column; gap: 3px; min-width: 0; text-align: left; scroll-snap-align: start; animation: in 0.5s both; }
  .art { position: relative; display: block; margin-bottom: 8px; border-radius: var(--cover-radius, 10px); box-shadow: 0 10px 24px #0007; transition: translate 0.25s, box-shadow 0.25s; }
  button:hover .art { translate: 0 -5px; box-shadow: 0 18px 34px #000a; }
  .go { position: absolute; right: 10px; bottom: 10px; display: grid; place-items: center; width: 42px; height: 42px; border-radius: 50%; background: var(--accent); color: #04130c; opacity: 0; transition: 0.2s; }
  button:hover .go, button:focus-visible .go { opacity: 1; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  small { color: var(--text-dim); font-size: 12px; }
  @keyframes in { from { opacity: 0; translate: 14px 0; } }
</style>
