<script>
  import Icon from './Icon.svelte';
  let { query = $bindable(), token = $bindable(), onLogin, onSearch, loading, history, onForget, onClear } = $props();
  let open = $state(false);

  function pick(text) {
    query = text;
    open = false;
    onSearch();
  }
  let input;

  function shortcut(e) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); input.focus(); input.select(); open = true; }
  }
</script>

<svelte:window onkeydown={shortcut} />

<header>
  <div class="search" onfocusout={(e) => { if (!e.currentTarget.contains(e.relatedTarget)) open = false; }}>
  <form onsubmit={(e) => { e.preventDefault(); open = false; onSearch(); }}>
    <Icon name="search" size={18} />
    <input bind:this={input} bind:value={query} placeholder="¿Qué querés escuchar?" aria-label="Buscar" onfocus={() => (open = true)} oninput={() => (open = true)} onclick={() => (open = true)} onkeydown={(e) => e.key === 'Escape' && (open = false)} />
    <kbd>Ctrl K</kbd>
  </form>
  {#if open && history.length}
    <!-- preventDefault evita que Safari/WebKit cierre la lista antes del clic -->
    <div class="history" onmousedown={(e) => e.preventDefault()} role="group" aria-label="Historial">
      <p>Búsquedas recientes <button onclick={onClear}>Borrar todo</button></p>
      {#each history as item (item)}
        <div class="item">
          <button class="text" onclick={() => pick(item)}>{item}</button>
          <button onclick={() => onForget(item)} aria-label="Quitar {item}"><Icon name="close" size={14} /></button>
        </div>
      {/each}
    </div>
  {/if}
  </div>
  {#if token}
    <span class="ok">Spotify conectado</span>
  {:else}
    <button class="login" onclick={onLogin} disabled={loading}>Conectar Spotify</button>
  {/if}
</header>

<style>
  header { display: flex; justify-content: space-between; align-items: center; gap: 16px; padding: 18px 32px; }
  .search { position: relative; flex: 1; max-width: 480px; }
  .history { position: absolute; top: calc(100% + 6px); left: 0; right: 0; z-index: 8; max-height: 320px; overflow-y: auto; padding: 8px; border-radius: 18px; background: #14161d; border: 1px solid var(--line); box-shadow: 0 20px 50px #000a; }
  .history p { display: flex; justify-content: space-between; margin: 4px 8px 8px; font-size: 12px; color: var(--text-dim); }
  .item { display: flex; border-radius: 10px; }
  .item:hover { background: var(--surface-hover); }
  .item button { padding: 9px 10px; }
  .text { flex: 1; text-align: left; }
  form { display: flex; align-items: center; gap: 10px; padding: 0 14px 0 16px; background: var(--surface); border: 1px solid var(--line); border-radius: 999px; color: var(--text-dim); transition: 0.2s; }
  form:focus-within { border-color: var(--accent); box-shadow: 0 0 0 4px #3ee6a022; }
  input { flex: 1; min-width: 0; background: none; border: 0; outline: 0; padding: 12px 0; color: var(--text); font: inherit; }
  kbd { font: 11px var(--body); border: 1px solid var(--line); border-radius: 6px; padding: 2px 6px; }
  .login { background: var(--accent); color: #04130c; border-radius: 999px; padding: 11px 22px; font-weight: 700; white-space: nowrap; }
  .ok { display: flex; align-items: center; gap: 8px; font-size: 12px; color: var(--text-dim); white-space: nowrap; }
  .ok::before { content: ''; width: 8px; height: 8px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 10px var(--accent); }
</style>
