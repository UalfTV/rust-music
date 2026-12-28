<script>let { playing = true } = $props();</script>
<span class={['eq', { paused: !playing }]} aria-hidden="true"><i></i><i></i><i></i></span>
<style>
  .eq { display: inline-flex; align-items: flex-end; gap: 2px; height: 14px; flex-shrink: 0; }
  i { width: 3px; height: 100%; background: var(--accent); border-radius: 2px; transform-origin: bottom; animation: b 0.9s ease-in-out infinite alternate; }
  i:nth-child(2) { animation-delay: -0.6s; }
  i:nth-child(3) { animation-delay: -0.3s; }
  .paused i { animation-play-state: paused; }
  @keyframes b { from { transform: scaleY(0.25); } to { transform: scaleY(1); } }
</style>
