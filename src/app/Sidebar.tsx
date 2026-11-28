// The views on the left, as one floating card: a greeting and one item per section with its icon
// (it opens in the panel on the right; the conversation is the main screen). Settings are the
// gear in the top bar, the listener's state is on the stage - neither is repeated here. In a narrow window only the icons stay.
import type { TabKey } from '../features/assistant/index.ts';
import { useT } from '../shared/i18n/useT.ts';
import { Icon, type IconName } from '../shared/ui/Icon.tsx';

const TABS: [TabKey, IconName][] = [
  ['chat', 'chat'],
  ['term', 'terminal'],
  ['agents', 'agents'],
  ['plan', 'plan'],
  ['claude', 'claude'],
  ['log', 'log'],
];

function greeting(): string {
  const h = new Date().getHours();
  return h < 5 || h >= 18 ? 'side.evening' : 'side.morning';
}

export function Sidebar({ tab, onTab }: { tab: TabKey; onTab: (t: TabKey) => void }) {
  const t = useT();
  return (
    <nav className="shell-side glass" aria-label={t('side.sections')}>
      <div className="side-hello side-label">
        <b>{t(greeting())}</b>
        <span className="muted">{t('side.what_today')}</span>
      </div>
      <div className="side-views side-label">{t('side.views')}</div>
      {TABS.map(([k, icon]) => (
        <button
          type="button"
          key={k}
          className={`side-nav ${k === tab ? 'selected' : ''}`}
          title={t(`tab.${k}`)}
          onClick={() => onTab(k)}
        >
          <Icon name={icon} />
          <span className="side-label">{t(`tab.${k}`)}</span>
        </button>
      ))}
    </nav>
  );
}
