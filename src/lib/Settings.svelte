<script>
  import { exportData, importData } from './backup.js';
  import { themes } from './themes.js';
  let { look = $bindable() } = $props();
  const groups = [
    ['theme', 'Color', Object.entries(themes).map(([id, t]) => [id, t.name])],
    ['black', 'Fondo base', [[false, 'Oscuro'], [true, 'Negro puro']]],
    ['bg', 'Fondo animado', [['cover', 'Tapa del disco'], ['colors', 'Luces de color'], ['none', 'Ninguno']]],
    ['effects', 'Vinilo en pantalla completa', [[true, 'Activado'], [false, 'Apagado']]],
    ['scale', 'Tamaño de la interfaz', [[0.9, 'Chica'], [1, 'Normal'], [1.15, 'Grande']]],
    ['card', 'Tamaño de las tapas', [[135, 'Chicas'], [175, 'Medianas'], [230, 'Grandes']]],
    ['radius', 'Bordes de las tapas', [[0, 'Rectos'], [10, 'Suaves'], [28, 'Redondos']]],
    ['early', 'Pasar al siguiente antes del final (si se cuela otro tema, subilo)', [[0, 'No'], [2, '2 s'], [5, '5 s'], [12, '12 s']]]
  ];

  let text = $state('');
  let message = $state('');

  async function exportar() {
    text = exportData();
    try {
      await navigator.clipboard.writeText(text);
      message = 'Copiado. Pegalo en un archivo de texto y guardalo.';
    } catch { message = 'Seleccioná el texto de abajo y copialo.'; }
  }

  function importar(value) {
    try {
      importData(value);
      location.reload();
    } catch (e) { message = e.message; }
  }

  async function fromFile(e) {
    const file = e.target.files[0];
    if (file) importar(await file.text());
    e.target.value = '';
  }
</script>

<h2>Ajustes</h2>
{#each groups as [key, label, options]}
  <fieldset>
    <legend>{label}</legend>
    {#each options as [value, name]}
      <button class={{ on: look[key] === value }} aria-pressed={look[key] === value} onclick={() => (look = { ...look, [key]: value })}>{name}</button>
    {/each}
  </fieldset>
{/each}

<fieldset>
  <legend>Copia de seguridad</legend>
  <button onclick={exportar}>Exportar</button>
  <button onclick={() => importar(text)} disabled={!text}>Importar lo pegado</button>
  <label>Importar archivo<input type="file" accept=".json,.txt" onchange={fromFile} /></label>
  <textarea bind:value={text} rows="4" placeholder="Acá aparece tu copia, o pegá una para importarla" spellcheck="false"></textarea>
  <p>{message || 'Importar reemplaza tus favoritos, playlists y ajustes actuales.'}</p>
</fieldset>

<style>
  h2 { font-size: 28px; margin-bottom: 20px; }
  fieldset { border: 1px solid var(--line); border-radius: 18px; padding: 8px 16px 16px; margin: 0 0 14px; max-width: 560px; background: var(--surface); }
  legend { font: 600 15px var(--display); padding: 0 6px; }
  button, label { display: inline-block; cursor: pointer; padding: 8px 18px; margin: 4px 6px 0 0; border-radius: 999px; background: var(--surface); }
  button.on { background: var(--accent); color: #04130c; font-weight: 700; }
  button:disabled { opacity: 0.4; }
  label input { display: none; }
  textarea { width: 100%; margin-top: 12px; resize: vertical; background: #0006; color: var(--text); border: 1px solid var(--line); border-radius: 12px; padding: 10px; font: 12px monospace; }
  p { margin: 8px 0 0; color: var(--text-dim); font-size: 12px; }
</style>
