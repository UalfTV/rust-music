<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  import { formatTime } from './utils.js';
  let { playlists, openId = $bindable(), onCreate, onRename, onDelete, onRemove, onPlay, onMove } = $props();
  let dragging = $state(null);

  let name = $state('');
  let confirming = $state(false);
  let open = $derived(playlists.find((p) => p.id === openId));
  let groups = $derived([
    ['Mis playlists', playlists.filter((p) => !p.mix)],
    ['Mixes guardados', playlists.filter((p) => p.mix)]
  ]);
  const count = (p) => `${p.tracks.length} ${p.tracks.length === 1 ? 'tema' : 'temas'}`;

  $effect(() => { openId; confirming = false; });

  function create(e) {
    e.preventDefault();
    if (!name.trim()) return;
    openId = onCreate(name.trim());
    name = '';
  }
</script>

{#if open}
  <button class="back" onclick={() => (openId = null)}>← Todas las playlists</button>
  <input class="title" value={open.name} aria-label="Nombre de la playlist" onchange={(e) => onRename(open.id, e.target.value)} />
  <p class="dim">{count(open)}</p>
  <div class="actions">
    <button class="main" disabled={!open.tracks.length} onclick={() => onPlay(open.tracks[0], open.tracks)}><Icon name="play" size={16} />Reproducir</button>
    <button onclick={() => (confirming ? (onDelete(open.id), (openId = null)) : (confirming = true))}>{confirming ? '¿Seguro? Tocá de nuevo' : 'Borrar playlist'}</button>
  </div>
  {#each open.tracks as track, i (track.uri)}
    <div class={['row', { dragging: dragging === i }]} role="listitem" draggable="true"
      ondragstart={(e) => { dragging = i; e.dataTransfer.setData('text/plain', track.uri); }}
      ondragover={(e) => e.preventDefault()}
      ondrop={(e) => { e.preventDefault(); if (dragging !== null) onMove(open.id, dragging, i); dragging = null; }}
      ondragend={() => (dragging = null)}>
      <span class="grip" aria-hidden="true">⠿</span>
      <button class="track" onclick={() => onPlay(track, open.tracks)}>
        <Cover {track} size="48px" />
        <span><b>{track.name}</b><small>{track.artists}</small></span>
        <small>{formatTime(track.duration_ms / 1000)}</small>
      </button>
      <button class="remove" disabled={i === 0} onclick={() => onMove(open.id, i, i - 1)} aria-label="Subir {track.name}">↑</button>
      <button class="remove" disabled={i === open.tracks.length - 1} onclick={() => onMove(open.id, i, i + 1)} aria-label="Bajar {track.name}">↓</button>
      <button class="remove" onclick={() => onRemove(open.id, track)} aria-label="Quitar {track.name}"><Icon name="close" size={16} /></button>
    </div>
  {:else}
    <p class="dim">Está vacía. Agregá temas con el botón + de cada canción.</p>
  {/each}
{:else}
  <h2>Playlists</h2>
  <form onsubmit={create}>
    <input bind:value={name} placeholder="Nombre de la nueva playlist" maxlength="60" />
    <button class="main">Crear</button>
  </form>
  {#each groups as [label, list]}
    {#if list.length}
      <h3>{label}</h3>
      <div class="grid">
        {#each list as p (p.id)}
          <button class="card" onclick={() => (openId = p.id)}>
            {#if p.tracks[0]}<Cover track={p.tracks[0]} />{:else}<span class="blank"><Icon name="queue" size={40} /></span>{/if}
            <b>{p.name}</b><small>{count(p)}</small>
          </button>
        {/each}
      </div>
    {/if}
  {/each}
{/if}

<style>
  h2 { font-size: 28px; margin-bottom: 16px; }
  h3 { margin: 24px 0 12px; }
  form, .actions { display: flex; gap: 8px; margin-bottom: 16px; }
  input { background: var(--surface); border: 1px solid var(--line); border-radius: 999px; padding: 10px 18px; color: var(--text); font: inherit; min-width: 0; width: 320px; }
  input.title { display: block; width: 100%; font: 800 36px var(--display); background: none; border-color: transparent; border-radius: 12px; padding: 4px 8px; margin: 8px 0 0 -8px; }
  input:focus { outline: 0; border-color: var(--accent); }
  .actions button, form button { display: flex; align-items: center; gap: 8px; padding: 10px 20px; border-radius: 999px; background: var(--surface); }
  .actions .main, form .main { background: var(--accent); color: #04130c; font-weight: 700; }
  button:disabled { opacity: 0.4; }
  .back, .dim, small { color: var(--text-dim); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--card, 175px), 1fr)); gap: 14px; }
  .card { display: flex; flex-direction: column; gap: 4px; padding: 12px; border-radius: 18px; background: var(--surface); text-align: left; min-width: 0; }
  .card:hover, .row:hover { background: var(--surface-hover); }
  .blank { aspect-ratio: 1; display: grid; place-items: center; border-radius: var(--cover-radius, 10px); background: var(--surface); }
  .row { display: flex; align-items: center; border-radius: 12px; }
  .track { display: flex; flex: 1; min-width: 0; align-items: center; gap: 14px; padding: 8px; text-align: left; }
  .track span { display: flex; flex: 1; flex-direction: column; min-width: 0; }
  b, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .grip { cursor: grab; padding-left: 8px; color: var(--text-dim); }
  .dragging { opacity: 0.4; }
  .remove { padding: 12px; color: var(--text-dim); }
</style>
