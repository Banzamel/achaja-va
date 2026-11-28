// Quick commands under the conversation: a spoken command as a button (sent to Achaja as if said),
// pausing the listener and showing the console (the set is edited in Settings → Look). Different
// from the sections on the left: those are views, these do something.
import { quickRequest, type QuickAction } from '../../../core/look/look.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';
import { AssistantService } from '../../assistant/index.ts';
import { LookService } from '../../look/index.ts';

const SAY_ICONS: IconName[] = ['agents', 'sun', 'tasks', 'chat', 'mail', 'calendar', 'plan', 'claude'];

export function QuickTiles() {
  const t = useT();
  const svc = useService(AssistantService);
  const { tick } = useStore(svc.store);
  const { look } = useStore(useService(LookService).store);
  const actions = look?.quick_actions ?? [];
  const run = (a: QuickAction) => {
    if (a.kind === 'pause') return svc.togglePause();
    if (a.kind === 'busy') return svc.toggleBusy();
    if (a.kind === 'console') return void commands.toggleConsole();
    const req = quickRequest(a);
    if (req) svc.request(req);
  };
  let said = 0;
  return (
    <div className="quick">
      {actions.map((a, i) => {
        const busy = tick?.busy?.[0] ?? false;
        const icon: IconName =
          a.kind === 'pause'
            ? tick?.paused
              ? 'mic'
              : 'pause'
            : a.kind === 'busy'
              ? 'mute'
              : a.kind === 'console'
                ? 'terminal'
                : SAY_ICONS[said++ % SAY_ICONS.length];
        const label =
          a.kind === 'pause' && tick?.paused ? t('btn.resume') : a.kind === 'busy' && busy ? t('busy.off') : a.label;
        return (
          <button
            type="button"
            key={i}
            className="quick-tile glass"
            onClick={() => run(a)}
            title={a.kind === 'say' ? a.text : label}
          >
            <Icon name={icon} size={22} />
            <span>{label}</span>
          </button>
        );
      })}
    </div>
  );
}
