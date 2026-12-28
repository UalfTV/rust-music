<script>
  import Cover from './Cover.svelte';
  let { stats, onPlay, onReset } = $props();
  let confirming = $state(false);

  let entries = $derived(Object.values(stats));
  let total = $derived(entries.reduce((n, e) => n + e.count, 0));
  let top = $derived([...entries].sort((a, b) => b.count - a.count).slice(0, 10));
  let artists = $derived.by(() => {
    const sum = new Map();
    for (const { track, count } of entries) {
      const name = track.artists.split(',')[0].trim();
      sum.set(name, (sum.get(name) ?? 0) + count);
    }
    return [...sum].sort((a, b) => b[1] - a[1]).slice(0, 5);
  });
  const times = (n) => `${n} ${n === 1 ? 'vez' : 'veces'}`;
</script>

<h2>Tus estadísticas</h2>
{#if !total}
  <p class="dim">Todavía no hay datos. Un tema cuenta después de 30 segundos.</p>
{:else}
  <p class="dim">{times(total)} escuchaste algo · {entries.length} temas distintos</p>
  <h3>Artistas</h3>
  {#each artists as [name, count]}
    <div class="artist">
      <span>{name}</span><small>{times(count)}</small>
      <i style:width="{(count / artists[0][1]) * 100}%"></i>
    </div>
  {/each}
  <h3>Temas más escuchados</h3>
  {#each top as { track, count }, i (track.uri)}
    <button class="row" onclick={() => onPlay(track, top.map((e) => e.track))}>
      <em>{i + 1}</em>
      <Cover {track} size="46px" />
      <span><b>{track.name}</b><small>{track.artists}</small></span>
      <small>{times(count)}</small>
    </button>
  {/each}
  <button class="reset" onclick={() => (confirming ? (onReset(), (confirming = false)) : (confirming = true))}>{confirming ? '¿Seguro? Tocá de nuevo' : 'Borrar estadísticas'}</button>
{/if}

<style>
  h2 { font-size: 28px; margin-bottom: 6px; }
  h3 { margin: 24px 0 10px; }
  .dim, small { color: var(--text-dim); }
  .artist { display: grid; grid-template-columns: 1fr auto; gap: 4px; max-width: 560px; margin-bottom: 10px; }
  i { grid-column: 1 / -1; height: 6px; border-radius: 3px; background: var(--accent); }
  .row { display: flex; align-items: center; gap: 14px; width: 100%; padding: 8px; border-radius: 12px; text-align: left; }
  .row:hover { background: var(--surface-hover); }
  .row span { display: flex; flex: 1; flex-direction: column; min-width: 0; }
  em { width: 22px; text-align: center; font: 800 18px var(--display); color: var(--accent); }
  b, .row small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .reset { margin-top: 20px; padding: 9px 18px; border-radius: 999px; background: var(--surface); }
</style>
