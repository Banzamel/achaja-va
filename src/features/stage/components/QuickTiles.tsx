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

// Spoken commands have no icon of their own, so they take these in turn.
const SAY_ICONS: IconName[] = ['agents', 'sun', 'tasks', 'chat', 'mail', 'calendar', 'plan', 'claude'];

// One icon per tile; `paused` swaps the pause tile's icon for the mic (it resumes).
function tileIcons(actions: QuickAction[], paused: boolean): IconName[] {
  let said = 0;
  return actions.map((action) => {
    if (action.kind === 'pause') return paused ? 'mic' : 'pause';
    if (action.kind === 'busy') return 'mute';
    if (action.kind === 'console') return 'terminal';
    return SAY_ICONS[said++ % SAY_ICONS.length];
  });
}

export function QuickTiles() {
  const t = useT();
  const service = useService(AssistantService);
  const { tick } = useStore(service.store);
  const { look } = useStore(useService(LookService).store);
  const actions = look?.quick_actions ?? [];
  const paused = !!tick?.paused;
  const busy = tick?.busy?.[0] ?? false;
  const icons = tileIcons(actions, paused);

  const run = (action: QuickAction) => {
    if (action.kind === 'pause') return service.togglePause();
    if (action.kind === 'busy') return service.toggleBusy();
    if (action.kind === 'console') return void commands.toggleConsole();
    const request = quickRequest(action);
    if (request) service.request(request);
  };

  const labelOf = (action: QuickAction): string => {
    if (action.kind === 'pause' && paused) return t('btn.resume');
    if (action.kind === 'busy' && busy) return t('busy.off');
    return action.label;
  };

  return (
    <div className="quick">
      {actions.map((action, i) => {
        const label = labelOf(action);
        return (
          <button
            type="button"
            key={i}
            className="quick-tile glass"
            onClick={() => run(action)}
            title={action.kind === 'say' ? action.text : label}
          >
            <Icon name={icons[i]} size={22} />
            <span>{label}</span>
          </button>
        );
      })}
    </div>
  );
}
