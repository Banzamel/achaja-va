// Start-up of the window: language and theme from the configuration, the services, then the
// window is shown once its first frame is drawn (no white flash).
import { AssistantService } from '../features/assistant/index.ts';
import { LookService } from '../features/look/index.ts';
import { commands, currentWindow, insideTauri, type AppInfo } from '../platform/index.ts';
import type { ServiceRegistry } from '../shared/hooks/services.tsx';
import { I18nService } from '../shared/i18n/I18nService.ts';
import { ThemeService } from '../shared/lib/ThemeService.ts';

function applyInfo(registry: ServiceRegistry, info: AppInfo) {
  const i18n = registry.get(I18nService);
  i18n.setLanguage(info.language);
  registry.get(ThemeService).setPreference(info.theme);
  const t = i18n.t;
  void commands.trayTexts({
    show: t('tray.show'),
    talk: t('btn.talk'),
    pause: t('btn.pause'),
    resume: t('btn.resume'),
    settings: t('tab.settings'),
    quit: t('menu.quit'),
  });
}

export async function startApp(registry: ServiceRegistry) {
  if (!insideTauri()) {
    registry.get(ThemeService).setPreference('auto');
    return;
  }
  // read once: it carries the one-time "start on Settings" flag
  const info = await commands.appInfo();
  applyInfo(registry, info);
  await registry.get(AssistantService).start(info);
  void registry.get(LookService).start();
}

// After Settings are saved: the window follows the new language and theme at once.
export async function applyConfig(registry: ServiceRegistry) {
  const info = await commands.appInfo();
  applyInfo(registry, info);
  registry.get(AssistantService).store.set({ info });
  void registry.get(LookService).refresh();
}

// The main window stays hidden when started with --minimized (it is shown from the tray).
export function showWhenDrawn(minimized: boolean) {
  if (!insideTauri() || minimized) return;
  window.requestAnimationFrame(() => window.requestAnimationFrame(() => void currentWindow.show()));
}
