// The tabs on top of the Today column, so one list is read at a time instead of a long scroll:
// each with its sign, its name and a badge - how many items, red when one is pressing, and a
// pulsing dot while something in it has not been seen. The round arrow reads everything at once.
import { hasNew, TODAY_TABS, type TabBadge, type TodayTab } from '../../../core/today/tabs.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';
import { CheckNow } from './CheckNow.tsx';

const ICONS: Record<TodayTab, IconName> = { waiting: 'bell', calendar: 'calendar', jira: 'jira', mail: 'mail' };
// Bigger counts read as "9+": the badge stays round.
const MAX_SHOWN = 9;

interface Props {
  tab: TodayTab;
  badges: Record<TodayTab, TabBadge>;
  seen: Record<TodayTab, string[]>;
  onTab: (tab: TodayTab) => void;
}

function badgeClass(badge: TabBadge, fresh: boolean): string {
  if (badge.urgent) return 'today-badge urgent';
  return fresh ? 'today-badge fresh' : 'today-badge';
}

export function TodayTabs({ tab, badges, seen, onTab }: Props) {
  const t = useT();
  return (
    <div className="today-tabs" role="tablist" aria-label={t('today.title')}>
      {TODAY_TABS.map((key) => {
        const badge = badges[key];
        const fresh = key !== tab && hasNew(badge, seen[key]);
        const count = badge.count > MAX_SHOWN ? `${MAX_SHOWN}+` : String(badge.count);
        return (
          <button
            key={key}
            type="button"
            role="tab"
            aria-selected={key === tab}
            className={`today-tab ${key === tab ? 'selected' : ''} ${fresh ? 'fresh' : ''}`}
            title={t(`today.tab_${key}`)}
            onClick={() => onTab(key)}
          >
            <span className="today-tab-icon">
              <Icon name={ICONS[key]} size={18} />
              {badge.count ? <span className={badgeClass(badge, fresh)}>{count}</span> : null}
            </span>
            <span className="today-tab-name">{t(`today.tab_${key}`)}</span>
          </button>
        );
      })}
      <CheckNow compact />
    </div>
  );
}
