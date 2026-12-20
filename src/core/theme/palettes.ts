// Achaja's look: neutral surfaces (white and light grey by day, graphite at night) with violet
// only in the elements that matter - the talk button, the selected section, the user's bubbles,
// the bars and the mic. State colours (green, red, orange, cyan) stay soft enough to rest the eyes.

import { ORZEL } from './orzel.ts';

export type Mode = 'light' | 'dark';
export type Palette = Record<string, string>;

export const PALETTES: Record<Mode, Palette> = {
  light: {
    bg: '#f3f4f7',
    surface: '#ffffff',
    surface2: '#f5f6f9',
    hover: '#eceef3',
    pressed: '#e2e5ec',
    border: '#e3e6ec',
    text: '#1f2230',
    muted: '#5f6475',
    faint: '#9a9fad',
    accent: '#7c4ddb',
    accent_hover: '#8b5ce6',
    accent_pressed: '#6a3fc9',
    on_accent: '#ffffff',
    accent_soft: '#efe8fd',
    accent_text: '#6236c4',
    select: '#e2d6fb',
    accent_fill: '#f6f1fe',
    mine: '#7c4ddb',
    mine_line: '#7c4ddb',
    mine_text: '#ffffff',
    green: '#2e9d6a',
    red: '#d1435b',
    orange: '#c27a12',
    grey: '#8a8f9c',
    note: '#6236c4',
    cyan: '#2b8fd6',
    violet: '#7c4ddb',
    trace: '#d9cdf5',
    trace2: '#cfe0f2',
    trace3: '#e3d6fb',
  },
  dark: {
    bg: '#17191e',
    surface: '#22252c',
    surface2: '#1c1e24',
    hover: '#2a2e36',
    pressed: '#31353f',
    border: '#2e323b',
    text: '#eceef2',
    muted: '#a3a8b4',
    faint: '#6b7080',
    accent: '#7c4ddb',
    accent_hover: '#8b5ce6',
    accent_pressed: '#6a3fc9',
    on_accent: '#ffffff',
    accent_soft: '#2c2443',
    accent_text: '#c4a8ff',
    select: '#3a2f5c',
    accent_fill: '#241f33',
    mine: '#6a3fc9',
    mine_line: '#6a3fc9',
    mine_text: '#ffffff',
    green: '#5fd3a0',
    red: '#ff7a8c',
    orange: '#f5b259',
    grey: '#6b7080',
    note: '#c4a8ff',
    cyan: '#6bb8f2',
    violet: '#a57bff',
    trace: '#3a2f5c',
    trace2: '#23384d',
    trace3: '#4a3a75',
  },
};

// The colour between `from` and `to` (amount = 0 -> from, amount = 1 -> to).
export function blend(from: string, to: string, amount: number): string {
  const rgb = (color: string) => [1, 3, 5].map((i) => parseInt(color.slice(i, i + 2), 16));
  const target = rgb(to);
  const channels = rgb(from).map((channel, i) => Math.round(channel + (target[i] - channel) * amount));
  return `#${channels.map((channel) => channel.toString(16).padStart(2, '0')).join('')}`;
}

// "auto" follows Windows' app mode (the WebView reports it as prefers-color-scheme).
// The palette of a style ("classic" violet or "orzel" blue) in a mode.
export function paletteFor(style: string, mode: Mode): Palette {
  return style === 'orzel' ? ORZEL[mode] : PALETTES[mode];
}

export function resolveMode(preference: string, systemDark: boolean): Mode {
  if (preference === 'light' || preference === 'dark') return preference;
  return systemDark ? 'dark' : 'light';
}

// CSS custom properties for a palette (--c-bg, --c-accent...), plus the title bar's colours.
export function cssVariables(palette: Palette): Record<string, string> {
  const vars: Record<string, string> = {};
  for (const [name, value] of Object.entries(palette)) vars[`--c-${name.replace(/_/g, '-')}`] = value;
  vars['--titlebar-bg'] = palette.bg;
  vars['--titlebar-line'] = palette.border;
  vars['--titlebar-text'] = palette.accent_text;
  vars['--titlebar-button'] = palette.muted;
  vars['--titlebar-button-hover'] = palette.hover;
  vars['--titlebar-button-hover-text'] = palette.text;
  vars['--titlebar-button-press'] = palette.pressed;
  vars['--window-border'] = palette.border;
  vars['--c-pill-bg'] = blend(palette.surface, palette.bg, 0.5);
  vars['--c-pill-line'] = blend(palette.trace, palette.bg, 0.45);
  vars['--c-pill-text'] = blend(palette.muted, palette.bg, 0.25);
  return vars;
}
