// Instala lo necesario para que Verso sea fondo de pantalla (detrás de los iconos).
// Uso, desde la carpeta del proyecto y con la app cerrada:   node instalar-fondo.mjs
// Guarda una copia .bak de cada archivo que modifica a mano.
import { execSync } from 'node:child_process';
import { copyFileSync, existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = dirname(fileURLToPath(import.meta.url));
const TAURI = join(ROOT, 'src-tauri');

function stop(message) {
  console.error('\n' + message);
  process.exit(1);
}

function run(command, cwd) {
  console.log('>', command);
  try { execSync(command, { cwd, stdio: 'inherit' }); }
  catch { stop('Falló ese paso. Copiame todo lo que salió arriba.'); }
}

const read = (file) => readFileSync(file, 'utf8');

function backup(file) {
  if (!existsSync(file + '.bak')) copyFileSync(file, file + '.bak');
}

function tauriMinor() {
  for (const lock of [join(TAURI, 'Cargo.lock'), join(ROOT, 'Cargo.lock')]) {
    if (!existsSync(lock)) continue;
    const found = read(lock).match(/name = "tauri"\r?\nversion = "2\.(\d+)/);
    if (found) return Number(found[1]);
  }
  return null;
}

if (!existsSync(join(ROOT, 'package.json')) || !existsSync(join(TAURI, 'Cargo.toml')))
  stop('Poné este archivo en la carpeta del proyecto (donde está package.json).');

const capability = join(TAURI, 'capabilities', 'verso-wallpaper.json');
if (!existsSync(capability)) stop('Falta src-tauri/capabilities/verso-wallpaper.json. Descomprimí verso.zip acá primero.');

const builder = /(tauri::)?Builder::default\(\)/;
const sources = readdirSync(join(TAURI, 'src'), { recursive: true })
  .filter((name) => name.endsWith('.rs'))
  .map((name) => join(TAURI, 'src', name))
  .filter((file) => builder.test(read(file)));
if (sources.length !== 1) stop("No pude ubicar 'Builder::default()'. Pasame main.rs y lib.rs.");

const version = (tauriMinor() ?? 12) >= 12 ? '4.1.0' : '4.0.0';
run(`cargo add tauri-plugin-wallpaper@=${version}`, TAURI);
run('cargo fetch', TAURI);

// Las versiones de Tauri en npm y en Rust tienen que coincidir
const minor = tauriMinor();
const pkg = JSON.parse(read(join(ROOT, 'package.json')));
const hasCli = Boolean(pkg.devDependencies?.['@tauri-apps/cli'] ?? pkg.dependencies?.['@tauri-apps/cli']);
const api = minor === null ? '' : `@tauri-apps/api@~2.${minor} `;
run(`npm install ${api}tauri-plugin-wallpaper@${version}`, ROOT);
if (hasCli && minor !== null) run(`npm install -D @tauri-apps/cli@~2.${minor}`, ROOT);

const source = sources[0];
const code = read(source);
if (!code.includes('tauri_plugin_wallpaper')) {
  backup(source);
  writeFileSync(source, code.replace(builder, (found) => `${found}\n        .plugin(tauri_plugin_wallpaper::init())`));
  console.log('Plugin registrado en', relative(ROOT, source));
}

const data = JSON.parse(read(capability));
if (!data.permissions.includes('wallpaper:default')) {
  backup(capability);
  data.permissions.push('wallpaper:default');
  writeFileSync(capability, JSON.stringify(data, null, 2) + '\n');
}

console.log(`\nListo. Ahora corré:  ${hasCli ? 'npx tauri dev' : 'cargo tauri dev'}`);
