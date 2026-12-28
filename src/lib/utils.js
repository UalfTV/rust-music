export function formatTime(seconds) {
  const s = Math.max(0, Math.floor(seconds || 0));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

export function cover(track) {
  return track?.image_url || track?.album_art || track?.image || track?.cover || track?.album_image || null;
}

// Color estable por tema, para cuando no hay tapa
export function hue(track) {
  let h = 0;
  for (const c of `${track?.album ?? ''}${track?.name ?? ''}`) h = (h * 31 + c.charCodeAt(0)) % 360;
  return h;
}
