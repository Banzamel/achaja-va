// A new version: downloading, ready (installs on quit, or "Install now"), or the result of a
// manual check.
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { AssistantService } from '../AssistantService.ts';

export function UpdateBanner() {
  const t = useT();
  const { tick, info } = useStore(useService(AssistantService).store);
  const update = tick?.update;
  if (!update || !update.phase) return null;

  const params = { version: update.version || info?.version || '', pct: update.pct, error: update.error };
  const text: Record<string, string> = {
    checking: update.manual ? t('upd.checking') : '',
    downloading: t('upd.downloading', params),
    ready: t('upd.ready', params),
    available: t('upd.available', params),
    latest: t('upd.none', { version: info?.version ?? '' }),
    error: t('upd.error', params),
  };
  if (!text[update.phase]) return null;

  return (
    <div className="banner update">
      <span className="grow">{text[update.phase]}</span>
      {update.phase === 'ready' ? (
        <Button variant="accent" onClick={() => void commands.updateInstall()}>
          {t('upd.install')}
        </Button>
      ) : null}
    </div>
  );
}
