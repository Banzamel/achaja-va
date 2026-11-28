// The centre of the stage: the big mic orb with the voice's bars (click = Talk, or Send while
// recording), ACHAJA, the state and the hint of voice commands, and what is being dictated or
// done right now.
import { busyFor, liveText } from '../../../core/assistant/stateKey.ts';
import { STATE_COLORS, type StateKey } from '../../../core/assistant/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ThemeService } from '../../../shared/lib/ThemeService.ts';
import { AssistantService, HintChip } from '../../assistant/index.ts';

const ACTIVE: StateKey[] = ['rec', 'wake', 'speak'];

export function Hero() {
  const t = useT();
  const svc = useService(AssistantService);
  const { key, tick, info } = useStore(svc.store);
  const { palette } = useStore(useService(ThemeService).store);
  const color = palette[STATE_COLORS[key]];
  const time = tick && key === 'busy' ? busyFor(tick, Date.now() / 1000) : '';
  const status = key === 'busy' ? t('st.busy_for', { time }).trim() : t(`st.${key}`);
  const dim = ['paused', 'off', 'closed', 'error'].includes(key);
  const live = tick ? liveText(key, tick) : { kind: 'none', text: '' };
  // the activity ("Pondering…") is already the state line; only dictation gets its own line
  const liveLine =
    live.kind === 'dictation'
      ? live.text
        ? `„${live.text}”`
        : t('live.rec', { end: info?.hint_words.end ?? '' })
      : '';
  return (
    <div className="hero">
      <button
        type="button"
        className={`hero-orb ${ACTIVE.includes(key) ? 'rec' : ''} ${key === 'busy' ? 'work' : ''} ${dim ? 'dim' : ''}`}
        style={{ ['--orb-ring' as string]: color }}
        onClick={() => svc.talk()}
        aria-label={key === 'rec' ? t('btn.send_rec') : t('btn.talk')}
      >
        <span className="hero-bars" aria-hidden="true">
          {[0, 1, 2, 3, 4, 5, 6].map((i) => (
            <i key={i} />
          ))}
        </span>
      </button>
      <h1 className="hero-name">ACHAJA</h1>
      <div className="hero-status">
        <span className="state-dot" style={{ background: color }} />
        <b>{status}</b>
      </div>
      {key === 'rec' ? <HintChip /> : null}
      {tick?.busy?.[0] ? <div className="hero-busy">🔇 {t(tick.busy[1] ? 'busy.on_call' : 'busy.on')}</div> : null}
      {liveLine ? <div className="hero-live glass">{liveLine}</div> : null}
    </div>
  );
}
