// The light or dark look of the windows: app.theme ("auto" follows Windows' app mode, which the
// WebView reports as prefers-color-scheme and updates live) in the chosen style (app.style:
// classic violet or Orzeł blue). Sets the palette as CSS variables and data-style for the CSS.
import { cssVariables, paletteFor, PALETTES, resolveMode, type Mode, type Palette } from '../../core/theme/palettes.ts';
import { Store } from './Store.ts';

export class ThemeService {
  readonly store = new Store<{ mode: Mode; palette: Palette }>({ mode: 'dark', palette: PALETTES.dark });
  private preference = 'auto';
  private style = 'classic';
  private readonly query = window.matchMedia('(prefers-color-scheme: dark)');

  constructor() {
    this.query.addEventListener('change', () => this.apply());
  }

  setPreference(preference: string) {
    this.preference = preference;
    this.apply();
  }

  setStyle(style: string) {
    if (style === this.style) return;
    this.style = style;
    this.apply();
  }

  private apply() {
    const mode = resolveMode(this.preference, this.query.matches);
    const palette = paletteFor(this.style, mode);
    const root = document.documentElement;
    for (const [name, value] of Object.entries(cssVariables(palette))) root.style.setProperty(name, value);
    root.dataset.theme = mode;
    root.dataset.style = this.style;
    root.style.colorScheme = mode;
    this.store.set({ mode, palette });
  }
}
