import { load, save } from './storage.js';

const KEYS = ['favs', 'playlists', 'recents', 'searches', 'stats', 'look', 'lyricsPrefs', 'offsets', 'versions'];

const isTrack = (t) => t && typeof t.uri === 'string' && typeof t.name === 'string' && typeof t.artists === 'string' && typeof t.duration_ms === 'number';
const tracks = (v) => Array.isArray(v) && v.every(isTrack);
const object = (v) => v && typeof v === 'object' && !Array.isArray(v);
const checks = {
  favs: tracks,
  recents: tracks,
  playlists: (v) => Array.isArray(v) && v.every((p) => p && typeof p.id === 'string' && typeof p.name === 'string' && tracks(p.tracks)),
  searches: (v) => Array.isArray(v) && v.every((s) => typeof s === 'string'),
  stats: (v) => object(v) && Object.values(v).every((e) => e && isTrack(e.track) && typeof e.count === 'number'),
  look: object,
  lyricsPrefs: object,
  offsets: object,
  versions: object
};

export function exportData() {
  const data = {};
  for (const key of KEYS) {
    const value = load(key, null);
    if (value !== null) data[key] = value;
  }
  return JSON.stringify({ app: 'verso', data });
}

// Valida todo antes de escribir, para no dejar la app con datos rotos
export function importData(text) {
  let file;
  try { file = JSON.parse(text); } catch { throw new Error('Eso no es una copia de Verso.'); }
  if (file?.app !== 'verso' || !object(file.data)) throw new Error('Eso no es una copia de Verso.');
  const entries = Object.entries(file.data).filter(([key]) => KEYS.includes(key));
  const bad = entries.find(([key, value]) => !checks[key](value));
  if (bad) throw new Error(`La copia está dañada (${bad[0]}).`);
  for (const [key, value] of entries) save(key, value);
}
