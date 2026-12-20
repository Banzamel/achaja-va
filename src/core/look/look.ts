// The window's look as pure calculations: the size of everything on big screens, where the
// desktop picture goes so it lines up with the real desktop behind the window, and what a quick
// command does.

export interface QuickAction {
  label: string;
  kind: 'say' | 'pause' | 'busy' | 'console';
  text: string;
}

export type Background = 'space' | 'wallpaper' | 'clear' | 'image' | 'solid';
export const BACKGROUNDS: Background[] = ['space', 'wallpaper', 'clear', 'image', 'solid'];
// Modes that show a picture behind the panels (the dim applies to them).
export const PICTURE_BACKGROUNDS: Background[] = ['wallpaper', 'clear', 'image'];

// "classic": violet glass over the night sky; "orzel": solid, inFakt's blue, its own logo.
export type Style = 'classic' | 'orzel';
// "it": every section; "business": without the technical ones (TECH_TABS).
export type Profile = 'it' | 'business';
export const STYLES: Style[] = ['classic', 'orzel'];
export const PROFILES: Profile[] = ['it', 'business'];

export interface Look {
  style: Style;
  profile: Profile;
  background: Background;
  stamp: string;
  // 0-80: how much the picture is darkened (lightened in the light theme)
  background_dim: number;
  ui_scale: string;
  fullscreen: boolean;
  quick_actions: QuickAction[];
}

// The page zoom. The design wants everything 1x on a 1920 px wide screen, 1.25x at 2560 and
// 1.75x at 3840 (physical pixels); Windows' own display scaling (devicePixelRatio) already gives
// part of that, so the page adds only the rest - never less than what Windows chose.
// A fixed factor from the settings wins.
const BASE_WIDTH = 1920;
// +0.25x per 640 physical pixels above BASE_WIDTH
const GROWTH_PER_PIXEL = 0.25 / 640;
const MAX_ZOOM = 1.75;
const MIN_FIXED = 0.75;
const MAX_FIXED = 2.5;

const clampZoom = (zoom: number) => Math.min(MAX_ZOOM, Math.max(1, zoom));

export function uiScale(cssWidth: number, pixelRatio: number, setting: string): number {
  const fixed = Number(setting);
  if (setting !== 'auto' && Number.isFinite(fixed) && fixed >= MIN_FIXED && fixed <= MAX_FIXED) return fixed;
  const ratio = pixelRatio > 0 ? pixelRatio : 1;
  const wanted = clampZoom(1 + (cssWidth * ratio - BASE_WIDTH) * GROWTH_PER_PIXEL);
  return Math.round(clampZoom(wanted / ratio) * 100) / 100;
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
export function backdropBox(geometry: Geometry): { left: number; top: number; width: number; height: number } {
  const scale = geometry.pxPerCss || 1;
  return {
    left: (geometry.monX - geometry.winX) / scale,
    top: (geometry.monY - geometry.winY) / scale,
    width: geometry.monW / scale,
    height: geometry.monH / scale,
  };
}

// The request a quick command sends (pause and console are handled by the window).
export function quickRequest(action: QuickAction): string | null {
  const text = action.text.trim();
  return action.kind === 'say' && text ? `type:${text}` : null;
}
