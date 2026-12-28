<script>
  import { cover, hue } from './utils.js';
  import { findCover } from './covers.js';
  let { track, lyrics, start, onClose } = $props();

  const lines = (lyrics.type === 'synced' ? lyrics.lines.map((l) => l.text) : lyrics.text.split('\n')).filter(Boolean);
  const first = lyrics.type === 'synced' ? Math.max(0, lines.indexOf(lyrics.lines[start]?.text)) : 0;
  let picked = $state([...lines.keys()].slice(first, first + 3));
  let preview = $state('');
  let message = $state('');
  let dialog;
  let blob;
  let art = null;

  function loadImage(url) {
    return new Promise((resolve) => {
      if (!url) return resolve(null);
      const img = new Image();
      img.crossOrigin = 'anonymous';
      img.onload = () => resolve(img);
      img.onerror = () => resolve(null);
      img.src = url;
    });
  }

  function wrap(ctx, text, width) {
    const out = [];
    let row = '';
    for (const word of text.split(' ')) {
      const next = row ? `${row} ${word}` : word;
      if (ctx.measureText(next).width > width && row) { out.push(row); row = word; }
      else row = next;
    }
    return [...out, row];
  }

  function clip(ctx, text, width) {
    if (ctx.measureText(text).width <= width) return text;
    while (text && ctx.measureText(`${text}…`).width > width) text = text.slice(0, -1);
    return `${text}…`;
  }

  function draw() {
    const canvas = Object.assign(document.createElement('canvas'), { width: 1080, height: 1350 });
    const ctx = canvas.getContext('2d');
    const h = hue(track);
    const gradient = ctx.createLinearGradient(0, 0, 1080, 1350);
    gradient.addColorStop(0, `hsl(${h} 60% 34%)`);
    gradient.addColorStop(1, `hsl(${h + 80} 55% 12%)`);
    ctx.fillStyle = gradient;
    ctx.fillRect(0, 0, 1080, 1350);
    if (art) {
      // Achicar y volver a agrandar da un desenfoque que anda en cualquier motor
      const tiny = Object.assign(document.createElement('canvas'), { width: 12, height: 12 });
      tiny.getContext('2d').drawImage(art, 0, 0, 12, 12);
      ctx.imageSmoothingQuality = 'high';
      ctx.drawImage(tiny, -135, 0, 1350, 1350);
      ctx.fillStyle = '#0008';
      ctx.fillRect(0, 0, 1080, 1350);
      ctx.drawImage(art, 80, 80, 180, 180);
    }
    const x = art ? 290 : 80;
    ctx.fillStyle = '#fff';
    ctx.font = "800 44px Outfit, sans-serif";
    ctx.fillText(clip(ctx, track.name, 1000 - x), x, 160);
    ctx.font = "500 32px Outfit, sans-serif";
    ctx.fillStyle = '#fffb';
    ctx.fillText(clip(ctx, track.artists, 1000 - x), x, 215);

    const chosen = [...picked].sort((a, b) => a - b).map((i) => lines[i]);
    let size = 76;
    let rows;
    do {
      ctx.font = `800 ${size}px Outfit, sans-serif`;
      rows = chosen.flatMap((text) => [...wrap(ctx, text, 920), '']);
      size -= 4;
    } while (rows.length * size * 1.25 > 880 && size > 24);
    ctx.fillStyle = '#fff';
    let y = 340 + size;
    for (const row of rows) {
      ctx.fillText(row, 80, y, 920);
      y += row ? size * 1.25 : size * 0.45;
    }
    ctx.font = "700 30px Outfit, sans-serif";
    ctx.fillStyle = '#fff9';
    ctx.fillText('Verso', 80, 1290);

    preview = canvas.toDataURL('image/png');
    canvas.toBlob((b) => (blob = b), 'image/png');
  }

  async function prepare() {
    await document.fonts.load('800 40px Outfit').catch(() => {});
    art = await loadImage(cover(track) || (await findCover(track.uri)));
    draw();
  }

  $effect(() => { dialog.showModal(); prepare(); });

  function toggle(i) {
    if (picked.includes(i)) picked = picked.filter((n) => n !== i);
    else if (picked.length < 6) picked = [...picked, i];
    message = '';
    draw();
  }

  async function copy() {
    try {
      await navigator.clipboard.write([new ClipboardItem({ 'image/png': blob })]);
      message = 'Imagen copiada ✓';
    } catch { message = 'No se pudo copiar. Probá con clic derecho sobre la imagen.'; }
  }
</script>

<dialog bind:this={dialog} onclose={onClose}>
  <div class="wrap">
    <div class="pick">
      <h2>Tarjeta de letra</h2>
      <p>Elegí hasta 6 versos.</p>
      <div class="list">
        {#each lines as text, i}
          <button class={{ on: picked.includes(i) }} aria-pressed={picked.includes(i)} onclick={() => toggle(i)}>{text}</button>
        {/each}
      </div>
    </div>
    <div class="side">
      {#if preview}<img src={preview} alt="Vista previa de la tarjeta" />{/if}
      <div class="actions">
        <button class="main" onclick={copy} disabled={!picked.length}>Copiar imagen</button>
        <a href={preview} download="verso-letra.png">Guardar PNG</a>
        <button onclick={onClose}>Cerrar</button>
      </div>
      <small>{message}</small>
    </div>
  </div>
</dialog>

<style>
  dialog { width: min(820px, 94vw); padding: 0; border: 1px solid var(--line); border-radius: 22px; background: #14161d; color: var(--text); }
  dialog::backdrop { background: #000b; }
  .wrap { display: grid; grid-template-columns: 1fr 300px; gap: 20px; padding: 20px; }
  p, small { color: var(--text-dim); }
  .list { max-height: 50vh; overflow-y: auto; }
  .list button { display: block; width: 100%; text-align: left; padding: 8px 12px; border-radius: 10px; }
  .list button.on { background: var(--surface-hover); box-shadow: inset 3px 0 var(--accent); }
  .side { display: flex; flex-direction: column; gap: 10px; }
  img { width: 100%; border-radius: 14px; }
  .actions { display: flex; flex-wrap: wrap; gap: 8px; }
  .actions button, a { padding: 9px 14px; border-radius: 999px; background: var(--surface); color: inherit; text-decoration: none; font-weight: 600; }
  .actions .main { background: var(--accent); color: #04130c; }
</style>
