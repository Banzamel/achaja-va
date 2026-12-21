// Quick commands under the conversation: a spoken command as a button (sent to Achaja as if said),
// pausing the listener, Mute and showing the console (the set is edited in Settings → Look). Icons only,
// the name in the tooltip. Different from the sections on the left: those are views, these act.
import { quickRequest, type QuickAction } from '../../../core/look/look.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';
import { AssistantService } from '../../assistant/index.ts';
import { LookService } from '../../look/index.ts';

// Spoken commands have no icon of their own, so they take these in turn.
const SAY_ICONS: IconName[] = ['agents', 'sun', 'tasks', 'chat', 'mail', 'calendar', 'plan', 'claude'];

const REPEATED: QuickAction['kind'][] = ['busy', 'console'];

// One icon per tile; `paused` swaps the pause tile's icon for the mic (it resumes).
function tileIcons(actions: QuickAction[], paused: boolean, muted: boolean): IconName[] {
  let said = 0;
  return actions.map((action) => {
    if (action.kind === 'pause') return paused ? 'mic' : 'pause';
    if (action.kind === 'busy') return muted ? 'mute' : 'voice';
    if (action.kind === 'console') return 'terminal';
    return SAY_ICONS[said++ % SAY_ICONS.length];
  });
}

export function QuickTiles() {
  const t = useT();
  const service = useService(AssistantService);
  const { tick } = useStore(service.store);
  const { look } = useStore(useService(LookService).store);
  // Mute is a button of the top bar and the console an entry of its menu: not repeated here
  const actions = (look?.quick_actions ?? []).filter((action) => !REPEATED.includes(action.kind));
  const paused = !!tick?.paused;
  const muted = !!tick?.muted;
  const icons = tileIcons(actions, paused, muted);

  const run = (action: QuickAction) => {
    if (action.kind === 'pause') return service.togglePause();
    // the tile once called Busy is Mute now (the same place in the settings)
    if (action.kind === 'busy') return service.toggleVoice();
    if (action.kind === 'console') return void commands.toggleConsole();
    const request = quickRequest(action);
    if (request) service.request(request);
  };

  const labelOf = (action: QuickAction): string => {
    if (action.kind === 'pause' && paused) return t('btn.resume');
    if (action.kind === 'busy') return t(muted ? 'voice.off' : 'voice.on');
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
            title={label}
            aria-label={label}
          >
            <Icon name={icons[i]} size={22} />
          </button>
        );
      })}
    </div>
  );
}
