// The views on the left, as one floating card: the work sections first, then the technical ones
// (Agents, Terminal, Claude, Log) - shown only in the IT profile (Settings → Look). Each opens in
// the panel on the right; Start is the main screen. Settings are the gear in the top bar. In a
// narrow window only the icons stay.
import type { TabKey } from '../features/assistant/index.ts';
import { LookService } from '../features/look/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { Icon, type IconName } from '../shared/ui/Icon.tsx';

const WORK_TABS: [TabKey, IconName][] = [
  ['chat', 'home'],
  ['tasks', 'tasks'],
  ['plan', 'plan'],
];

const TECH_TABS: [TabKey, IconName][] = [
  ['agents', 'agents'],
  ['term', 'terminal'],
  ['claude', 'claude'],
  ['log', 'log'],
];

interface Props {
  tab: TabKey;
  onTab: (tab: TabKey) => void;
}

function NavButton({
  tab,
  icon,
  selected,
  onTab,
}: {
  tab: TabKey;
  icon: IconName;
  selected: boolean;
  onTab: Props['onTab'];
}) {
  const t = useT();
  return (
    <button
      type="button"
      className={`side-nav ${selected ? 'selected' : ''}`}
      title={t(`tab.${tab}`)}
      aria-current={selected ? 'page' : undefined}
      onClick={() => onTab(tab)}
    >
      <Icon name={icon} />
      <span className="side-label">{t(`tab.${tab}`)}</span>
    </button>
  );
}

export function Sidebar({ tab, onTab }: Props) {
  const t = useT();
  const { look } = useStore(useService(LookService).store);
  const technical = (look?.profile ?? 'it') === 'it';
  const list = (tabs: [TabKey, IconName][]) =>
    tabs.map(([key, icon]) => <NavButton key={key} tab={key} icon={icon} selected={key === tab} onTab={onTab} />);
  return (
    <nav className="shell-side glass" aria-label={t('side.sections')}>
      <div className="side-views side-label">{t('side.views')}</div>
      {list(WORK_TABS)}
      {technical ? (
        <>
          <div className="side-views side-label">{t('side.technical')}</div>
          {list(TECH_TABS)}
        </>
      ) : null}
    </nav>
  );
}
