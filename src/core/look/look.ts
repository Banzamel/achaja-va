// The window's look as pure calculations: the size of everything on big screens, where the
// desktop picture goes so it lines up with the real desktop behind the window, and what a quick
// command does.

export interface QuickAction {
  label: string;
  kind: 'say' | 'pause' | 'busy' | 'console';
  text: string;
}

export interface Look {
  background: 'space' | 'wallpaper' | 'image' | 'solid';
  stamp: string;
  ui_scale: string;
  fullscreen: boolean;
  quick_actions: QuickAction[];
}

// The page zoom. The design wants everything 1x on a 1920 px wide screen, 1.25x at 2560 and
// 1.75x at 3840 (physical pixels); Windows' own display scaling (devicePixelRatio) already gives
// part of that, so the page adds only the rest - never less than what Windows chose.
// A fixed factor from the settings wins.
export function uiScale(cssWidth: number, pixelRatio: number, setting: string): number {
  const fixed = Number(setting);
  if (setting !== 'auto' && Number.isFinite(fixed) && fixed >= 0.75 && fixed <= 2.5) return fixed;
  const ratio = pixelRatio > 0 ? pixelRatio : 1;
  const wanted = Math.min(1.75, Math.max(1, 1 + (cssWidth * ratio - 1920) * 0.000390625));
  return Math.round(Math.min(1.75, Math.max(1, wanted / ratio)) * 100) / 100;
}

export interface Geometry {
  // physical pixels
  winX: number;
  winY: number;
  monX: number;
  monY: number;
  monW: number;
  monH: number;
  // the monitor's scale factor times the page zoom: physical px per CSS px of the page
  pxPerCss: number;
}

// The picture covers the whole monitor and is shifted by the window's place on it, so the part
// inside the window is the part of the desktop it covers.
export function backdropBox(g: Geometry): { left: number; top: number; width: number; height: number } {
  const k = g.pxPerCss || 1;
  return { left: (g.monX - g.winX) / k, top: (g.monY - g.winY) / k, width: g.monW / k, height: g.monH / k };
}

// The request a quick command sends (pause and console are handled by the window).
export function quickRequest(a: QuickAction): string | null {
  return a.kind === 'say' && a.text.trim() ? `type:${a.text.trim()}` : null;
}
