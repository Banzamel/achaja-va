// Achaja's state on Start: the big mic orb with the voice's bars (click = Talk, or Send while
// recording; the Classic style), the state and the hint of voice commands, and what is being
// dictated or done right now. "compact" leaves the orb out - the command bar's mic does its job.
import { busyFor, liveText } from '../../../core/assistant/stateKey.ts';
import { STATE_COLORS, type StateKey } from '../../../core/assistant/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ThemeService } from '../../../shared/lib/ThemeService.ts';
import { AssistantService, HintChip } from '../../assistant/index.ts';

const ACTIVE: StateKey[] = ['rec', 'wake', 'speak'];
const DIM: StateKey[] = ['muted', 'paused', 'off', 'closed', 'error'];
const BAR_COUNT = 7;
const BARS = Array.from({ length: BAR_COUNT }, (_, i) => i);

export function Hero({ compact = false }: { compact?: boolean }) {
  const t = useT();
  const service = useService(AssistantService);
  const { key, tick, info } = useStore(service.store);
  const { palette } = useStore(useService(ThemeService).store);
  const color = palette[STATE_COLORS[key]];
  const time = tick && key === 'busy' ? busyFor(tick, Date.now() / 1000) : '';
  const status = key === 'busy' ? t('st.busy_for', { time }).trim() : t(`st.${key}`);
  const orbClass = [
    'hero-orb',
    ACTIVE.includes(key) ? 'rec' : '',
    key === 'busy' ? 'work' : '',
    DIM.includes(key) ? 'dim' : '',
  ].join(' ');

  // The activity ("Pondering…") is already the state line; only dictation gets its own line.
  const liveLine = (): string => {
    const live = tick ? liveText(key, tick) : { kind: 'none', text: '' };
    if (live.kind !== 'dictation') return '';
    if (live.text) return `„${live.text}”`;
    return t('live.rec', { end: info?.hint_words.end ?? '' });
  };
  const live = liveLine();

  return (
    <div className={`hero ${compact ? 'compact' : ''}`}>
      {compact ? null : (
        <button
          type="button"
          className={orbClass}
          style={{ ['--orb-ring' as string]: color }}
          onClick={() => service.talk()}
          aria-label={key === 'rec' ? t('btn.send_rec') : t('btn.talk')}
        >
          <span className="hero-bars" aria-hidden="true">
            {BARS.map((i) => (
              <i key={i} />
            ))}
          </span>
        </button>
      )}
      <div className="hero-status">
        <span className="state-dot" style={{ background: color }} />
        <b>{status}</b>
      </div>
      {key === 'rec' ? <HintChip /> : null}
      {tick?.busy?.[0] ? <div className="hero-busy">🔇 {t(tick.busy[1] ? 'busy.on_call' : 'busy.on')}</div> : null}
      {live ? <div className="hero-live glass">{live}</div> : null}
    </div>
  );
}
