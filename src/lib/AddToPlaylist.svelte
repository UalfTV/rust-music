<script>
  let { track, playlists, onAdd, onCreate, onClose } = $props();
  let dialog;
  let name = $state('');
  $effect(() => { dialog.showModal(); });

  function create(e) {
    e.preventDefault();
    if (!name.trim()) return;
    onCreate(name.trim(), [track]);
    onClose();
  }
</script>

<dialog bind:this={dialog} onclose={onClose} onclick={(e) => e.target === dialog && onClose()}>
  <div>
    <h2>Agregar a playlist</h2>
    <p>{track.name}</p>
    {#each playlists as p (p.id)}
      {@const has = p.tracks.some((t) => t.uri === track.uri)}
      <button class="item" disabled={has} onclick={() => { onAdd(p.id, track); onClose(); }}>{p.name}{has ? ' ✓' : ''}</button>
    {/each}
    <form onsubmit={create}>
      <input bind:value={name} placeholder="Nueva playlist" maxlength="60" />
      <button>Crear</button>
    </form>
  </div>
</dialog>

<style>
  dialog { width: 340px; padding: 0; border: 1px solid var(--line); border-radius: 20px; background: #14161d; color: var(--text); }
  dialog::backdrop { background: #000a; }
  dialog > div { padding: 20px; }
  p { color: var(--text-dim); margin: 4px 0 14px; }
  .item { display: block; width: 100%; text-align: left; padding: 10px 12px; border-radius: 10px; }
  .item:hover:not(:disabled) { background: var(--surface-hover); }
  .item:disabled { opacity: 0.5; }
  form { display: flex; gap: 8px; margin-top: 12px; }
  input { flex: 1; min-width: 0; background: var(--surface); border: 1px solid var(--line); border-radius: 999px; padding: 9px 16px; color: var(--text); font: inherit; }
  form button { background: var(--accent); color: #04130c; border-radius: 999px; padding: 9px 18px; font-weight: 700; }
</style>
