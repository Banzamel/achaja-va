// The app's service instances, created once and found by components through useService.
import { AssistantService } from '../features/assistant/index.ts';
import { ClaudeService } from '../features/claudeAccount/index.ts';
import { LookService } from '../features/look/index.ts';
import { SettingsService } from '../features/settings/index.ts';
import { TodayService } from '../features/today/index.ts';
import { ServiceRegistry } from '../shared/hooks/services.tsx';
import { I18nService } from '../shared/i18n/I18nService.ts';
import { ThemeService } from '../shared/lib/ThemeService.ts';
import { ModalService } from '../shared/ui/modal/ModalService.ts';
import { applyConfig } from './startApp.ts';

export function createServices(): ServiceRegistry {
  const registry = new ServiceRegistry();
  const i18n = registry.add(I18nService, new I18nService());
  const theme = registry.add(ThemeService, new ThemeService());
  registry.add(ModalService, new ModalService());
  registry.add(AssistantService, new AssistantService(i18n));
  registry.add(ClaudeService, new ClaudeService());
  registry.add(TodayService, new TodayService());
  const look = registry.add(LookService, new LookService());
  // the style comes with the look (config.json app.style), read at start and after Settings
  look.store.subscribe(() => theme.setStyle(look.store.get().look?.style ?? 'classic'));
  registry.add(SettingsService, new SettingsService(() => applyConfig(registry)));
  return registry;
}
