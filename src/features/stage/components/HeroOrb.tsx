// The Classic style's mic orb with the voice's bars: a click = Talk, or Send while recording. Its
// ring has the colour of Achaja's state.
import { STATE_COLORS, type StateKey } from '../../../core/assistant/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ThemeService } from '../../../shared/lib/ThemeService.ts';
import { AssistantService } from '../../assistant/index.ts';

const ACTIVE: StateKey[] = ['rec', 'wake', 'speak'];
const DIM: StateKey[] = ['muted', 'paused', 'off', 'closed', 'error'];
const BAR_COUNT = 7;
const BARS = Array.from({ length: BAR_COUNT }, (_, i) => i);

export function HeroOrb() {
  const t = useT();
  const service = useService(AssistantService);
  const { key } = useStore(service.store);
  const { palette } = useStore(useService(ThemeService).store);
  const orbClass = [
    'hero-orb',
    ACTIVE.includes(key) ? 'rec' : '',
    key === 'busy' ? 'work' : '',
    DIM.includes(key) ? 'dim' : '',
  ].join(' ');
  const label = key === 'rec' ? t('btn.send_rec') : t('btn.talk');
  return (
    <button
      type="button"
      className={orbClass}
      style={{ ['--orb-ring' as string]: palette[STATE_COLORS[key]] }}
      onClick={() => service.talk()}
      aria-label={label}
      title={label}
    >
      <span className="hero-bars" aria-hidden="true">
        {BARS.map((i) => (
          <i key={i} />
        ))}
      </span>
    </button>
  );
}
