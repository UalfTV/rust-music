<script>
  import Icon from './Icon.svelte';
  import Cover from './Cover.svelte';
  let { page = $bindable(), recents = [], onPlay, onMix, wallpaper, onWallpaper } = $props();
  const items = [['home', 'Inicio', 'home'], ['favs', 'Favoritos', 'heart'], ['lists', 'Playlists', 'queue'], ['lyrics', 'Letra', 'lyrics'], ['stats', 'Estadísticas', 'stats'], ['settings', 'Ajustes', 'settings']];
</script>

<aside>
  <h1><span class="logo" aria-hidden="true"><i></i><i></i><i></i></span>Verso</h1>
  <nav>
    {#each items as [id, label, icon]}
      <button class={['nav', { active: page === id }]} onclick={() => (page = id)}><Icon name={icon} />{label}</button>
    {/each}
    <button class="nav mix" onclick={onMix}><Icon name="mix" />Mix para vos</button>
    <button class={['nav', { active: wallpaper }]} onclick={onWallpaper} aria-pressed={wallpaper}><Icon name="screen" />{wallpaper ? 'Quitar fondo' : 'Fondo de pantalla'}</button>
  </nav>
  {#if recents.length}
    <h3>Escuchado hace poco</h3>
    <div class="recents">
      {#each recents as track (track.uri)}
        <button class="recent" onclick={() => onPlay(track)}>
          <Cover {track} size="40px" />
          <span><b>{track.name}</b><small>{track.artists}</small></span>
        </button>
      {/each}
    </div>
  {/if}
</aside>

<style>
  aside { overflow-y: auto; grid-column: 1; grid-row: 1; display: flex; flex-direction: column; min-height: 0; padding: 24px 12px 8px; margin: 12px 0 0 12px; border: 1px solid var(--line); border-radius: 22px; background: #0b0d12a8; backdrop-filter: blur(30px); }
  h1 { display: flex; align-items: center; gap: 8px; font-size: 22px; font-weight: 800; margin: 0 12px 28px; }
  .logo { display: flex; flex-direction: column; justify-content: center; gap: 3px; width: 30px; height: 30px; padding: 0 6px; border-radius: 9px; background: var(--accent); }
  .logo i { height: 3px; border-radius: 2px; background: #06140e; }
  .logo i:nth-child(1) { width: 70%; }
  .logo i:nth-child(3) { width: 50%; }
  nav { flex-shrink: 0; display: flex; flex-direction: column; gap: 4px; }
  .nav { display: flex; gap: 14px; align-items: center; padding: 11px 12px; border-radius: 12px; color: var(--text-dim); font-weight: 600; }
  .nav:hover, .nav.active { color: var(--text); background: var(--surface); }
  .nav.active { box-shadow: inset 3px 0 var(--accent); }
  .nav { transition: background 0.2s, color 0.2s, translate 0.2s; }
  .nav:hover { translate: 3px 0; }
  .mix { margin-top: 10px; color: var(--accent); border: 1px solid var(--line); }
  h3 { font-size: 11px; text-transform: uppercase; letter-spacing: 0.12em; color: var(--text-dim); margin: 28px 12px 10px; }
  .recents { flex-shrink: 0; }
  .recent { display: flex; gap: 10px; align-items: center; width: 100%; padding: 6px 12px; border-radius: 10px; text-align: left; }
  .recent:hover { background: var(--surface-hover); }
  .recent span { display: flex; flex-direction: column; min-width: 0; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; font-size: 12.5px; }
  small { color: var(--text-dim); font-size: 11.5px; }
</style>
