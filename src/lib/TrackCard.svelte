<script>
  let { track, isCurrent, isPlaying, onClick } = $props();
  let hovered = $state(false);
</script>

<button class="card" class:current={isCurrent} onmouseenter={() => hovered = true} onmouseleave={() => hovered = false} onclick={onClick}>
  <div class="cover-wrap">
    {#if track.cover_url}
      <img src={track.cover_url} alt={track.name} loading="lazy" />
    {:else}
      <div class="cover-placeholder">♪</div>
    {/if}
    <div class="play-btn" class:visible={hovered || isCurrent}>
      <svg width="22" height="22" viewBox="0 0 24 24" fill="currentColor">
        {#if isPlaying}
          <rect x="6" y="5" width="4" height="14"/><rect x="14" y="5" width="4" height="14"/>
        {:else}
          <polygon points="6,4 20,12 6,20"/>
        {/if}
      </svg>
    </div>
  </div>
  <div class="meta">
    <div class="name" title={track.name}>{track.name}</div>
    <div class="artist">{track.artists}</div>
  </div>
</button>

<style>
  .card { background: var(--bg-elevated); border-radius: 8px; padding: 14px; text-align: left; transition: background 0.2s; border: 1px solid transparent; }
  .card:hover { background: var(--bg-highlight); }
  .card.current { border-color: var(--accent); }
  .cover-wrap { position: relative; aspect-ratio: 1; border-radius: 6px; overflow: hidden; margin-bottom: 12px; background: #2a2a2a; }
  .cover-wrap img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .cover-placeholder { width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; font-size: 48px; color: var(--text-muted); }
  .play-btn { position: absolute; right: 10px; bottom: 10px; width: 44px; height: 44px; border-radius: 50%; background: var(--accent); color: #000; display: flex; align-items: center; justify-content: center; box-shadow: 0 8px 16px rgba(0,0,0,0.4); opacity: 0; transform: translateY(8px); transition: all 0.2s ease; }
  .play-btn.visible { opacity: 1; transform: translateY(0); }
  .name { font-weight: 700; font-size: 14px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-bottom: 4px; }
  .artist { font-size: 13px; color: var(--text-sub); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
