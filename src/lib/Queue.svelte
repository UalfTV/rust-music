<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  let { current, next, onPlay, onClose, onSave } = $props();
  let saved = $state(false);
  $effect(() => { current?.uri; saved = false; });
</script>

<aside aria-label="Cola de reproducción">
  <header><h2>A continuación</h2><button onclick={onClose} aria-label="Cerrar"><Icon name="close" /></button></header>
  {#if current}
    <button class="save" disabled={saved} onclick={() => { onSave(); saved = true; }}>{saved ? 'Guardado en Playlists ✓' : 'Guardar esta cola como mix'}</button>
  {/if}
  {#each next as track (track.uri)}
    <button class="row" onclick={() => onPlay(track)}>
      <Cover {track} size="44px" />
      <span><b>{track.name}</b><small>{track.artists}</small></span>
    </button>
  {:else}
    <p>{current ? 'No hay más temas en la cola.' : 'Poné un tema para armar la cola.'}</p>
  {/each}
</aside>

<style>
  aside { position: fixed; top: 0; right: 0; bottom: 112px; width: 320px; z-index: 5; overflow-y: auto; padding: 20px 14px; background: #101218; border-left: 1px solid var(--line); animation: in 0.25s ease-out; }
  header { display: flex; justify-content: space-between; align-items: center; margin: 0 6px 14px; }
  .save { width: 100%; padding: 10px; margin-bottom: 10px; border-radius: 999px; border: 1px solid var(--line); color: var(--accent); font-weight: 600; }
  h2 { font-size: 18px; }
  .row { display: flex; align-items: center; gap: 12px; width: 100%; padding: 8px 6px; border-radius: 12px; text-align: left; }
  .row:hover { background: var(--surface-hover); }
  span { display: flex; flex-direction: column; min-width: 0; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  small, p { color: var(--text-dim); }
  p { margin: 0 6px; }
  @keyframes in { from { transform: translateX(100%); } }
</style>
