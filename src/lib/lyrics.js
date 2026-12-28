// Busca letras directo en LRCLIB (tiene CORS abierto, no hace falta pasar por Rust)
const API = 'https://lrclib.net/api';
const HEADERS = { 'Lrclib-Client': 'Verso v0.9.0' };
import { load, save } from './storage.js';

const cache = new Map();
const chosen = load('versions', {}); // versión elegida a mano para cada tema

async function request(path, params) {
  const res = await fetch(`${API}${path}?${new URLSearchParams(params)}`, { headers: HEADERS });
  if (res.status === 404) return null;
  if (res.status === 429) {
    const wait = res.headers.get('Retry-After');
    throw new Error(`LRCLIB pide esperar${wait ? ` ${wait} s` : ''} antes de reintentar.`);
  }
  if (!res.ok) throw new Error(`LRCLIB respondió ${res.status}`);
  return res.json();
}

// Saca "- Remastered 2011", "(feat. X)", etc., que suelen romper la coincidencia
export function cleanTitle(title) {
  return title
    .replace(/\s*[([](feat|ft|with|con)\b[^)\]]*[)\]]/gi, '')
    .replace(/\s+-\s+.*(remaster|version|versión|edit|live|en vivo|mono|stereo).*$/i, '')
    .trim();
}

export function parseLRC(text) {
  const lines = [];
  for (const row of text.split('\n')) {
    const stamps = [...row.matchAll(/\[(\d+):(\d+(?:\.\d+)?)\]/g)];
    const content = row.replace(/\[[^\]]*\]/g, '').trim();
    for (const [, m, s] of stamps) lines.push({ time: Number(m) * 60 + Number(s), text: content });
  }
  return lines.sort((a, b) => a.time - b.time);
}

function toLyrics(rec, seconds) {
  if (!rec) return null;
  if (rec.instrumental) return { id: rec.id, type: 'instrumental' };
  // Los tiempos solo sirven si la versión dura casi lo mismo
  const base = { id: rec.id };
  const sameCut = !seconds || Math.abs(rec.duration - seconds) <= 4;
  if (rec.syncedLyrics && sameCut) return { ...base, type: 'synced', lines: parseLRC(rec.syncedLyrics) };
  if (rec.plainLyrics) return { ...base, type: 'plain', text: rec.plainLyrics };
  return null;
}

// Resultados de búsqueda, del más parecido al menos parecido
async function candidates(track) {
  const artist = track.artists.split(',')[0].trim();
  const title = cleanTitle(track.name);
  const seconds = Math.round(track.duration_ms / 1000);
  let found = (await request('/search', { track_name: title, artist_name: artist })) ?? [];
  if (!found.length) {
    // Búsqueda libre, filtrando para no traer la letra de otro tema
    const norm = (s) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
    const loose = (await request('/search', { q: `${title} ${artist}` })) ?? [];
    found = loose.filter((r) => norm(r.trackName).includes(norm(title)) && norm(r.artistName).includes(norm(artist)));
  }
  const score = (r) => (r.syncedLyrics ? 0 : 1000) + Math.abs(r.duration - seconds);
  return found.sort((a, b) => score(a) - score(b));
}

export async function nextVersion(track, currentId) {
  const seconds = Math.round(track.duration_ms / 1000);
  const list = (await candidates(track)).filter((r) => r.syncedLyrics || r.plainLyrics);
  if (!list.length) return null;
  const rec = list[(list.findIndex((r) => r.id === currentId) + 1) % list.length];
  const result = toLyrics(rec, seconds);
  if (!result) return null;
  chosen[track.uri] = rec.id;
  save('versions', chosen);
  cache.set(track.uri, result);
  return result;
}

export async function getLyrics(track) {
  if (cache.has(track.uri)) return cache.get(track.uri);

  const artist = track.artists.split(',')[0].trim();
  const seconds = Math.round(track.duration_ms / 1000);

  if (chosen[track.uri]) {
    const saved = toLyrics(await request(`/get/${chosen[track.uri]}`, {}), seconds);
    if (saved) { cache.set(track.uri, saved); return saved; }
  }

  let result = toLyrics(
    await request('/get', { track_name: track.name, artist_name: artist, album_name: track.album, duration: seconds }),
    seconds
  );

  if (!result) {
    for (const rec of await candidates(track)) {
      result = toLyrics(rec, seconds);
      if (result) break;
    }
  }

  result ??= { type: 'none' };
  cache.set(track.uri, result);
  return result;
}
