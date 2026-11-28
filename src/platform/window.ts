// The current window (show once rendered, which window this page is), events from the native
// side, the folder picker, the clipboard.
import { getCurrentWebview } from '@tauri-apps/api/webview';
import { currentMonitor, getCurrentWindow } from '@tauri-apps/api/window';
import { listen } from '@tauri-apps/api/event';
import { isTauri } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export const insideTauri = () => isTauri();

export const currentWindow = {
  show: async () => {
    const w = getCurrentWindow();
    await w.show();
    await w.setFocus();
  },
  close: () => getCurrentWindow().close(),
  label: () => (insideTauri() ? getCurrentWindow().label : 'main'),
};

// A native event ("achaja://quit-ask", "achaja://model-progress"); returns the unlisten function.
export function onEvent<T>(name: string, handler: (payload: T) => void): Promise<() => void> {
  if (!insideTauri()) return Promise.resolve(() => undefined);
  return listen<T>(name, (e) => handler(e.payload));
}

// Where the window is on its monitor (physical pixels), for the desktop picture behind it.
export async function windowGeometry(zoom: number) {
  const w = getCurrentWindow();
  const [pos, mon] = await Promise.all([w.innerPosition(), currentMonitor()]);
  return {
    winX: pos.x,
    winY: pos.y,
    monX: mon?.position.x ?? 0,
    monY: mon?.position.y ?? 0,
    monW: mon?.size.width ?? window.screen.width,
    monH: mon?.size.height ?? window.screen.height,
    pxPerCss: (mon?.scaleFactor ?? window.devicePixelRatio) * zoom,
  };
}

// Moving or resizing the window; returns the unlisten function.
export async function onWindowPlace(handler: () => void): Promise<() => void> {
  if (!insideTauri()) return () => undefined;
  const w = getCurrentWindow();
  const offs = await Promise.all([w.onMoved(handler), w.onResized(handler), w.onScaleChanged(handler)]);
  return () => offs.forEach((off) => off());
}

// The page zoom: everything grows on 2K / 4K screens.
export async function setPageZoom(factor: number) {
  if (insideTauri()) await getCurrentWebview().setZoom(factor);
}

export async function isFullscreen(): Promise<boolean> {
  return insideTauri() ? getCurrentWindow().isFullscreen() : false;
}

export async function setFullscreen(on: boolean) {
  if (insideTauri()) await getCurrentWindow().setFullscreen(on);
}

export async function pickImage(): Promise<string | null> {
  const picked = await open({
    multiple: false,
    filters: [{ name: 'Obraz', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }],
  });
  return typeof picked === 'string' ? picked : null;
}

export async function pickFolder(): Promise<string | null> {
  const picked = await open({ directory: true, multiple: false });
  return typeof picked === 'string' ? picked : null;
}

export async function copyToClipboard(text: string): Promise<void> {
  await navigator.clipboard.writeText(text);
}
