// The left column: the views as one floating card - the work sections first, then the technical
// ones (Agents, Terminal, Claude, Log), shown only in the IT profile (Settings → Look) - and "Your
// day" under it. A section shows a badge when it waits for the user (Terminal: Claude asks for a
// yes) or works (Agents: how many). Each opens in the panel on the right; Start is the main
// screen. In a narrow window only the icons stay.
import { AssistantService, type TabKey } from '../features/assistant/index.ts';
import { LookService } from '../features/look/index.ts';
import { DayGlance, TodayService } from '../features/today/index.ts';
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

interface Badge {
  text: string;
  tone: 'alert' | 'live';
}

function useBadges(): Partial<Record<TabKey, Badge>> {
  const { key } = useStore(useService(AssistantService).store);
  const { agents } = useStore(useService(TodayService).store);
  const working = agents.filter((agent) => agent.working).length;
  const badges: Partial<Record<TabKey, Badge>> = {};
  if (key === 'wait' || key === 'dialog') badges.term = { text: '!', tone: 'alert' };
  if (working) badges.agents = { text: String(working), tone: 'live' };
  return badges;
}

function NavButton({
  tab,
  icon,
  selected,
  badge,
  onTab,
}: {
  tab: TabKey;
  icon: IconName;
  selected: boolean;
  badge?: Badge;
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
      <span className="side-icon">
        <Icon name={icon} />
      </span>
      <span className="side-label">{t(`tab.${tab}`)}</span>
      {badge ? <span className={`side-badge ${badge.tone}`}>{badge.text}</span> : null}
    </button>
  );
}

export function Sidebar({ tab, onTab }: Props) {
  const t = useT();
  const { look } = useStore(useService(LookService).store);
  const badges = useBadges();
  const technical = (look?.profile ?? 'it') === 'it';
  const list = (tabs: [TabKey, IconName][]) =>
    tabs.map(([key, icon]) => (
      <NavButton key={key} tab={key} icon={icon} selected={key === tab} badge={badges[key]} onTab={onTab} />
    ));
  return (
    <div className="shell-left">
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
      <DayGlance />
    </div>
  );
}
