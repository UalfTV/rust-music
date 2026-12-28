// Fondo de pantalla: segunda ventana colocada detrás de los iconos del escritorio
import { emit, listen } from '@tauri-apps/api/event';
import { getCurrentWindow, primaryMonitor } from '@tauri-apps/api/window';
import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
import { attach, detach, reset } from 'tauri-plugin-wallpaper';

const LABEL = 'wallpaper';

export function isWallpaper() {
  try { return getCurrentWindow().label === LABEL; } catch { return false; }
}

async function remove(win) {
  await detach(LABEL).catch(console.warn);
  await win.close();
  await reset().catch(console.warn); // repinta el fondo original (Windows)
}

export async function toggleWallpaper(onClosed) {
  const existing = await WebviewWindow.getByLabel(LABEL);
  if (existing) { await remove(existing); return false; }
  const win = new WebviewWindow(LABEL, {
    url: 'index.html',
    title: 'Verso - Fondo',
    decorations: false,
    maximized: true,
    skipTaskbar: true,
    focus: false
  });
  await new Promise((resolve, reject) => {
    win.once('tauri://created', resolve);
    win.once('tauri://error', (e) => reject(new Error(String(e.payload))));
  });
  try {
    const monitor = await primaryMonitor();
    await attach({ windowLabel: LABEL, monitor: monitor?.name ?? undefined });
  } catch (e) {
    await win.close();
    throw new Error(`no se pudo poner detrás de los iconos (¿corriste instalar-fondo.py?). ${e}`);
  }
  win.once('tauri://destroyed', onClosed);
  return true;
}

export const sendState = (state) => emit('verso:state', state);
export const onHello = (handler) => listen('verso:hello', handler);

export async function onState(handler) {
  const stop = await listen('verso:state', (e) => handler(e.payload));
  await emit('verso:hello'); // "ya estoy, mandame lo que suena"
  return stop;
}

// Al cerrar Verso, quitar también el fondo
export function closeWithMain() {
  return getCurrentWindow().onCloseRequested(async () => {
    const win = await WebviewWindow.getByLabel(LABEL);
    if (win) await remove(win);
  });
}
