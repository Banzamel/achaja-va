// The views on the left, as one floating card: a greeting and one item per section with its icon
// (it opens in the panel on the right; the conversation is the main screen). Settings are the
// gear in the top bar, the listener's state is on the stage - neither is repeated here. In a narrow window only the icons stay.
import type { TabKey } from '../features/assistant/index.ts';
import { useT } from '../shared/i18n/useT.ts';
import { Icon, type IconName } from '../shared/ui/Icon.tsx';

const TABS: [TabKey, IconName][] = [
  ['chat', 'chat'],
  ['tasks', 'tasks'],
  ['term', 'terminal'],
  ['agents', 'agents'],
  ['plan', 'plan'],
  ['claude', 'claude'],
  ['log', 'log'],
];

// The evening greeting runs from 18:00 until 5:00 in the morning.
const EVENING_FROM = 18;
const MORNING_FROM = 5;

function greeting(): string {
  const hour = new Date().getHours();
  return hour < MORNING_FROM || hour >= EVENING_FROM ? 'side.evening' : 'side.morning';
}

export function Sidebar({ tab, onTab }: { tab: TabKey; onTab: (tab: TabKey) => void }) {
  const t = useT();
  return (
    <nav className="shell-side glass" aria-label={t('side.sections')}>
      <div className="side-hello side-label">
        <b>{t(greeting())}</b>
        <span className="muted">{t('side.what_today')}</span>
      </div>
      <div className="side-views side-label">{t('side.views')}</div>
      {TABS.map(([key, icon]) => (
        <button
          type="button"
          key={key}
          className={`side-nav ${key === tab ? 'selected' : ''}`}
          title={t(`tab.${key}`)}
          onClick={() => onTab(key)}
        >
          <Icon name={icon} />
          <span className="side-label">{t(`tab.${key}`)}</span>
        </button>
      ))}
    </nav>
  );
}
