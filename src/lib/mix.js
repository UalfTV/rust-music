// Arma una cola variada. No toca el audio: los temas suenan enteros, uno atrás del otro.
export function buildMix(sources, size = 30) {
  const pool = [...new Map(sources.flat().map((t) => [t.uri, t])).values()];
  for (let i = pool.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1));
    [pool[i], pool[j]] = [pool[j], pool[i]];
  }
  const artist = (t) => t.artists.split(',')[0].trim();
  const mix = [];
  while (pool.length && mix.length < size) {
    const last = mix.at(-1);
    const i = pool.findIndex((t) => !last || artist(t) !== artist(last));
    mix.push(...pool.splice(Math.max(i, 0), 1));
  }
  return mix;
}
