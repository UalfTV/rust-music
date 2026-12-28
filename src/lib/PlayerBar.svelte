<script>
  import Cover from './Cover.svelte';
  import Icon from './Icon.svelte';
  import { formatTime } from './utils.js';
  let { currentTrack, playing, elapsed, onToggle, onNext, onPrev, onShowLyrics, liked, onFav, shuffle, repeat, onShuffle, onRepeat, onQueue, onAdd, sleepLeft, onSleep } = $props();
  let total = $derived((currentTrack?.duration_ms ?? 0) / 1000);
</script>

<footer>
  <div class="info">
    {#if currentTrack}
      <Cover track={currentTrack} size="60px" />
      <div class="names"><strong>{currentTrack.name}</strong><small>{currentTrack.artists}</small></div>
      <button class={{ on: liked }} onclick={() => onFav(currentTrack)} aria-label="Favorito" aria-pressed={liked}><Icon name="heart" size={18} /></button>
      <button onclick={() => onAdd(currentTrack)} aria-label="Agregar a playlist"><Icon name="plus" size={20} /></button>
    {/if}
  </div>
  <div class="center">
    <div class="controls">
      <button class={{ on: shuffle }} onclick={onShuffle} aria-label="Aleatorio" aria-pressed={shuffle}><Icon name="shuffle" size={17} /></button>
      <button onclick={onPrev} disabled={!currentTrack} aria-label="Anterior"><Icon name="prev" /></button>
      <button class="play" onclick={onToggle} disabled={!currentTrack} aria-label={playing ? 'Pausar' : 'Reproducir'}><Icon name={playing ? 'pause' : 'play'} size={18} /></button>
      <button onclick={onNext} disabled={!currentTrack} aria-label="Siguiente"><Icon name="next" /></button>
      <button class={['rep', { on: repeat !== 'off' }]} onclick={onRepeat} aria-label="Repetir: {repeat}" title="Repetir: {repeat === 'off' ? 'no' : repeat === 'all' ? 'todo' : 'este tema'}"><Icon name="repeat" size={17} />{#if repeat === 'one'}<sup>1</sup>{/if}</button>
    </div>
    <div class="progress">
      <span>{formatTime(elapsed)}</span>
      <div class="bar"><div style:width="{total ? (elapsed / total) * 100 : 0}%"></div></div>
      <span>{formatTime(total)}</span>
    </div>
  </div>
  <div class="right">
    <button class={['pill', { on: sleepLeft }]} onclick={onSleep} aria-label="Temporizador para dormir" title="Temporizador para dormir"><Icon name="moon" size={16} />{#if sleepLeft}{sleepLeft}′{/if}</button>
    <button class="pill" onclick={onQueue} aria-label="Cola"><Icon name="queue" size={16} /></button>
    <button class="pill" onclick={onShowLyrics} disabled={!currentTrack}><Icon name="lyrics" size={16} />Letra</button>
  </div>
</footer>

<style>
  footer { grid-column: 1 / -1; grid-row: 2; display: grid; grid-template-columns: 1fr minmax(280px, 1.6fr) 1fr; align-items: center; gap: 16px; padding: 0 20px; margin: 12px; background: #10121aa8; backdrop-filter: blur(30px) saturate(1.4); border: 1px solid var(--line); border-radius: 22px; box-shadow: 0 16px 40px #0007; }
  .info { display: flex; align-items: center; gap: 12px; min-width: 0; }
  .names { display: flex; flex-direction: column; min-width: 0; }
  strong, small { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  strong { font: 600 15px var(--display); }
  small { color: var(--text-dim); font-size: 12px; }
  .center { display: flex; flex-direction: column; gap: 8px; }
  .controls { display: flex; justify-content: center; align-items: center; gap: 22px; }
  .play { display: grid; place-items: center; width: 42px; height: 42px; border-radius: 50%; background: var(--text); color: #08090c; transition: transform 0.15s; }
  .play:not(:disabled):hover { transform: scale(1.08); }
  button:disabled { opacity: 0.35; }
  .progress { display: flex; align-items: center; gap: 10px; font-size: 11px; color: var(--text-dim); font-variant-numeric: tabular-nums; }
  .bar { flex: 1; height: 5px; border-radius: 3px; background: var(--surface-hover); overflow: hidden; }
  .bar div { height: 100%; background: var(--accent); box-shadow: 0 0 12px var(--accent); transition: width 0.2s linear; }
  .right { display: flex; justify-content: flex-end; gap: 8px; }
  .on { color: var(--accent); }
  .rep { position: relative; }
  sup { position: absolute; top: -6px; right: -6px; font-size: 9px; font-weight: 800; }
  .pill { display: flex; align-items: center; gap: 8px; padding: 9px 16px; border-radius: 999px; background: var(--surface); font-weight: 600; }
</style>
