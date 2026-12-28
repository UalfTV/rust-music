// Si search_tracks no trae la tapa, se la pide al oEmbed público de Spotify
import { load, save } from './storage.js';

const cache = load('covers', {});
const pending = new Map();

export function findCover(uri) {
  if (cache[uri]) return Promise.resolve(cache[uri]);
  const id = /track[:/]([A-Za-z0-9]+)/.exec(uri)?.[1];
  if (!id) return Promise.resolve(null);
  if (!pending.has(uri)) {
    pending.set(uri, fetch(`https://open.spotify.com/oembed?url=https://open.spotify.com/track/${id}`)
      .then((r) => (r.ok ? r.json() : null))
      .then((data) => {
        const url = data?.thumbnail_url ?? null;
        if (url) { cache[uri] = url; save('covers', cache); }
        return url;
      })
      .catch((e) => { console.warn('No se pudo traer la tapa:', e); pending.delete(uri); return null; }));
  }
  return pending.get(uri);
}
