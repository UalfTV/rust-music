<script>
  import { onMount } from 'svelte';
  import Backdrop from './Backdrop.svelte';
  import Cover from './Cover.svelte';
  import { onState } from './wallpaper.js';

  let data = $state.raw(null);
  let clock = $state(0);
  let time = $state(new Date());
  const sparks = Array.from({ length: 24 }, (_, i) => ({
    x: (i * 41) % 100, size: 3 + (i % 4) * 2, time: 14 + (i % 7) * 3, delay: -(i * 2.3)
  }));

  onMount(() => {
    let stop;
    onState((next) => (data = next)).then((s) => (stop = s));
    const id = setInterval(() => (time = new Date()), 1000);
    return () => { stop?.(); clearInterval(id); };
  });

  // Avanza cuadro a cuadro entre aviso y aviso de la ventana principal
  $effect(() => {
    const anchor = data?.elapsed ?? 0;
    const playing = data?.playing;
    const at = performance.now();
    clock = anchor;
    if (!playing) return;
    let frame = requestAnimationFrame(function tick(t) {
      clock = anchor + Math.min(Math.max(t - at, 0) / 1000, 1.5);
      frame = requestAnimationFrame(tick);
    });
    return () => cancelAnimationFrame(frame);
  });

  let synced = $derived(data?.lyrics?.type === 'synced' ? data.lyrics.lines : null);
  let now = $derived(clock + (data?.offset ?? 0));
  let active = $derived(synced ? synced.findLastIndex((l) => l.time <= now) : -1);
  let visible = $derived(synced ? synced.map((l, i) => ({ ...l, i })).slice(Math.max(0, active - 1), Math.max(0, active) + 4) : []);
  let progress = $derived.by(() => {
    if (active < 0) return 0;
    const start = synced[active].time;
    const end = synced[active + 1]?.time ?? start + 5;
    return Math.min(1, ((now - start) / Math.max(end - start, 0.1)) * 1.15);
  });
  let total = $derived((data?.track?.duration_ms ?? 0) / 1000);

  // Cada palabra se llena según su parte de la línea (estimado)
  function words(text) {
    const list = (text || '♪').split(/\s+/);
    const length = list.reduce((n, w) => n + w.length + 1, 0);
    let used = 0;
    return list.map((word) => {
      const from = used / length;
      used += word.length + 1;
      return { word, from, span: (word.length + 1) / length };
    });
  }
  const fill = (w) => Math.round(Math.max(0, Math.min(1, (progress - w.from) / w.span)) * 100);
</script>

<div class={['wall', { playing: data?.playing }]}>
  {#if data?.track}
    <Backdrop track={data.track} />
  {/if}
  <div class="sparks" aria-hidden="true">
    {#each sparks as s}
      <i style:left="{s.x}%" style:width="{s.size}px" style:height="{s.size}px" style:animation-duration="{s.time}s" style:animation-delay="{s.delay}s"></i>
    {/each}
  </div>

  {#if data?.track}
    <div class="art">
      <div class="float"><div class="cover-box"><Cover track={data.track} /></div></div>
      {#key data.track.uri}
        <h1>{data.track.name}</h1>
        <p>{data.track.artists}</p>
      {/key}
      <div class="bar"><div style:width="{total ? Math.min(100, (clock / total) * 100) : 0}%"></div></div>
    </div>
    <div class="lyrics">
      {#each visible as line (line.i)}
        <p class={['line', { now: line.i === active, past: line.i < active }]} style:--d={Math.abs(line.i - Math.max(active, 0))}>
          {#if line.i === active}
            {#each words(line.text) as w}<span class="word" style:--p="{fill(w)}%">{w.word}</span>{' '}{/each}
          {:else}{line.text || '♪'}{/if}
        </p>
      {:else}
        {#if data.lyrics?.type === 'plain'}
          <div class="roll"><p>{data.lyrics.text}</p></div>
        {:else}
          <p class="line now">{data.lyrics ? (data.lyrics.type === 'instrumental' ? 'Instrumental ♪' : 'Sin letra para este tema') : 'Buscando la letra…'}</p>
        {/if}
      {/each}
    </div>
  {:else}
    <p class="waiting">Poné un tema en Verso</p>
  {/if}
  <time>{time.toLocaleTimeString('es-AR', { hour: '2-digit', minute: '2-digit', hour12: false })}</time>
</div>

<style>
  .wall { position: relative; isolation: isolate; height: 100vh; display: grid; grid-template-columns: 40% 1fr; align-items: center; gap: 4vw; padding: 6vh 5vw 10vh; overflow: hidden; user-select: none;
    background: linear-gradient(135deg, #1b1440, #08090c 60%, #06302a); }
  .sparks { position: absolute; inset: 0; z-index: -1; }
  .sparks i { position: absolute; bottom: -2vh; border-radius: 50%; background: #fff; opacity: 0; animation: up linear infinite; }
  .art { text-align: center; min-width: 0; }
  .float { animation: float 7s ease-in-out infinite alternate; }
  .cover-box { width: min(30vw, 54vh); margin: 0 auto 4vh; --cover-radius: 3vh; border-radius: 3vh; box-shadow: 0 4vh 10vh #000b, 0 0 6vh #ffffff22; scale: 0.92; transition: scale 0.8s cubic-bezier(0.2, 0.8, 0.2, 1); }
  .playing .cover-box { scale: 1; animation: glow 3s ease-in-out infinite alternate; }
  h1 { font-size: 3.8vh; animation: rise 0.7s both; }
  .art p { margin: 1vh 0 2vh; font-size: 2.3vh; color: #fffb; animation: rise 0.7s 0.1s both; }
  .bar { width: min(22vw, 40vh); height: 0.6vh; margin: 0 auto; border-radius: 1vh; background: #fff3; overflow: hidden; }
  .bar div { height: 100%; background: #fff; }
  .lyrics { min-width: 0; }
  .line { font: 800 5.4vh/1.2 var(--display); letter-spacing: -0.02em; margin: 0 0 3.2vh; opacity: calc(0.5 - var(--d, 0) * 0.09); filter: blur(calc(var(--d, 0) * 0.12vh)); scale: 0.9; transform-origin: left; text-wrap: balance;
    transition: opacity 0.6s, filter 0.6s, scale 0.6s cubic-bezier(0.2, 0.8, 0.2, 1); animation: enter 0.6s; }
  .line.now { opacity: 1; filter: none; scale: 1; }
  .word { background: linear-gradient(90deg, #fff var(--p), #fff5 var(--p)); background-clip: text; -webkit-background-clip: text; color: transparent; }
  .roll { height: 70vh; overflow: hidden; mask-image: linear-gradient(transparent, #000 20%, #000 80%, transparent); }
  .roll p { white-space: pre-wrap; font: 700 3.6vh/1.7 var(--display); animation: roll 120s linear both paused; }
  .playing .roll p { animation-play-state: running; }
  .waiting { grid-column: 1 / -1; text-align: center; font: 800 5vh var(--display); }
  time { position: absolute; top: 3vh; right: 3vw; font: 300 7vh var(--display); color: #fffc; }
  @keyframes rise { from { opacity: 0; translate: 0 2vh; } }
  @keyframes enter { from { translate: 0 4vh; } }
  @keyframes float { from { translate: 0 -1vh; rotate: -1deg; } to { translate: 0 1.4vh; rotate: 1deg; } }
  @keyframes glow { to { box-shadow: 0 4vh 10vh #000b, 0 0 10vh #ffffff44; } }
  @keyframes up { 10% { opacity: 0.45; } 90% { opacity: 0.2; } to { translate: 4vw -108vh; opacity: 0; } }
  @keyframes roll { from { translate: 0 35vh; } to { translate: 0 -100%; } }
</style>
