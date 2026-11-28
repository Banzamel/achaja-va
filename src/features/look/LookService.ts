// The window's look at run time: the page zoom for 2K / 4K screens, the desktop picture (loaded
// once per change of its stamp) and where it goes so it lines up with the desktop behind the
// window. Re-checked every minute (a new wallpaper) and whenever the window moves or resizes.
import { backdropBox, uiScale, type Look } from '../../core/look/look.ts';
import { commands, insideTauri, isFullscreen, onWindowPlace, setFullscreen, setPageZoom, windowGeometry } from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';

export interface LookState {
  look: Look | null;
  url: string | null;
  box: { left: number; top: number; width: number; height: number } | null;
  zoom: number;
  fullscreen: boolean;
}

const RECHECK_MS = 60_000;

export class LookService {
  readonly store = new Store<LookState>({ look: null, url: null, box: null, zoom: 1, fullscreen: false });

  private stamp = '';
  private started = false;
  private placing = 0;

  async start() {
    if (this.started || !insideTauri()) return;
    this.started = true;
    await this.refresh();
    window.setInterval(() => void this.refresh(), RECHECK_MS);
    window.addEventListener('resize', () => this.schedulePlace());
    window.addEventListener('keydown', (e) => {
      if (e.key === 'F11') {
        e.preventDefault();
        void this.toggleFullscreen();
      }
    });
    await onWindowPlace(() => this.schedulePlace());
  }

  // After Settings are saved and every minute: the mode, the picture and the zoom.
  async refresh() {
    const look = await commands.lookInfo().catch(() => null);
    if (!look) return;
    this.store.set({ look });
    await this.applyZoom();
    if (look.stamp !== this.stamp) await this.loadPicture(look.stamp);
    await this.place();
  }

  async toggleFullscreen() {
    await setFullscreen(!this.store.get().fullscreen).catch(() => undefined);
    this.schedulePlace();
  }

  private async applyZoom() {
    const { look, zoom } = this.store.get();
    // the width the page would have at zoom 1
    const next = uiScale(window.innerWidth * zoom, window.devicePixelRatio / zoom, look?.ui_scale ?? 'auto');
    if (Math.abs(next - zoom) < 0.01) return;
    this.store.set({ zoom: next });
    await setPageZoom(next).catch(() => undefined);
  }

  private async loadPicture(stamp: string) {
    this.stamp = stamp;
    const old = this.store.get().url;
    let url: string | null = null;
    if (stamp) {
      const bytes = await commands.wallpaperBytes().catch(() => null);
      if (bytes && bytes.byteLength) url = URL.createObjectURL(new Blob([bytes]));
    }
    this.store.set({ url });
    if (old) URL.revokeObjectURL(old);
  }

  private schedulePlace() {
    window.clearTimeout(this.placing);
    this.placing = window.setTimeout(() => {
      void this.applyZoom().then(() => this.place());
    }, 60);
  }

  private async place() {
    this.store.set({ fullscreen: await isFullscreen().catch(() => false) });
    const g = await windowGeometry(this.store.get().zoom).catch(() => null);
    if (g) this.store.set({ box: backdropBox(g) });
  }
}
