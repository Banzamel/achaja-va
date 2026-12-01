// The current window for the shared title bar (src/shared/ui/titlebar): its buttons, and the sizes
// that tell whether it is maximized and whether Windows draws its border.
import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

// A full-screen window on macOS cannot be minimized, and hiding the window itself leaves a black
// one behind: the app hides as Cmd+H does (main_window::hide; the Dock icon brings it back).
const MAC = navigator.userAgent.includes('Mac');

export const windowFrame = {
  minimize: () => (MAC ? invoke<void>('hide_window') : getCurrentWindow().minimize()),
  toggleMaximize: () => getCurrentWindow().toggleMaximize(),
  close: () => getCurrentWindow().close(),
  async measure() {
    const win = getCurrentWindow();
    const [maximized, outer, inner] = await Promise.all([win.isMaximized(), win.outerSize(), win.innerSize()]);
    return { maximized, outerWidth: outer.width, innerWidth: inner.width };
  },
  onResized: (handler: () => void) => getCurrentWindow().onResized(() => handler()),
};
