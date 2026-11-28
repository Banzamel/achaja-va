// Demo mode of the dev server (http://localhost:1420/?demo, ?demo=busy): the window runs in a
// browser with made-up but plentiful data, so the layout can be judged with everything filled
// in. It stands in for the native side by answering Tauri's IPC; never part of a release build
// (main.tsx loads it only under import.meta.env.DEV).
import { demoChat, demoTick } from './chat.ts';
import { demoSetup } from './setup.ts';
import { demoToday } from './today.ts';

type Handler = (args: Record<string, unknown>) => unknown;

// The window and event plugins: a plain screen, nothing to listen to.
const plugins: Record<string, unknown> = {
  'plugin:window|inner_position': { x: 0, y: 0 },
  'plugin:window|current_monitor': null,
  'plugin:window|is_fullscreen': false,
  'plugin:event|listen': 0,
};

export function installDemo(mode: string) {
  const handlers: Record<string, Handler> = {
    ...demoToday(),
    ...demoSetup(),
    ...demoChat(),
    tick: (a) => demoTick(mode, Number(a.feedAfter ?? 0)),
    // the app's 2K / 4K page zoom, here as CSS zoom (the browser's own zoom stays the user's)
    'plugin:webview|set_webview_zoom': (a) => {
      document.documentElement.style.zoom = String(a.value ?? 1);
    },
  };
  const invoke = async (cmd: string, args: Record<string, unknown> = {}) => {
    const h = handlers[cmd];
    if (h) return h(args);
    if (cmd in plugins) return plugins[cmd];
    if (cmd.startsWith('plugin:')) return null;
    return null;
  };
  const w = window as unknown as Record<string, unknown>;
  w.isTauri = true;
  w.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => undefined };
  w.__TAURI_INTERNALS__ = {
    invoke,
    transformCallback: () => 0,
    unregisterCallback: () => undefined,
    convertFileSrc: (p: string) => p,
    metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main', windowLabel: 'main' } },
  };
}
