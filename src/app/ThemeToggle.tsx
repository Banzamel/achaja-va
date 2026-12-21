// The light/dark switch of the top bar: flips the look at once and keeps it (app.theme). "Auto"
// (follow the system) stays a choice in Settings → Look.
import { commands } from '../platform/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { ThemeService } from '../shared/lib/ThemeService.ts';
import { Icon } from '../shared/ui/Icon.tsx';

export function ThemeToggle() {
  const t = useT();
  const theme = useService(ThemeService);
  const { mode } = useStore(theme.store);
  const next = mode === 'dark' ? 'light' : 'dark';
  const label = t(next === 'light' ? 'theme.to_light' : 'theme.to_dark');
  const flip = () => {
    theme.setPreference(next);
    void commands.setTheme(next);
  };
  return (
    <button type="button" className="top-btn glass" onClick={flip} aria-label={label} title={label}>
      <Icon name={next === 'light' ? 'sun' : 'moon'} />
    </button>
  );
}
