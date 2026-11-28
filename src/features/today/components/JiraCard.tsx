// My open Jira issues on the Today column (wide screens only): the key and title of the first few.
import type { NewsOverview } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

const SHOWN = 3;

export function JiraCard({ news }: { news: NewsOverview | null }) {
  const t = useT();
  const count = news?.open_issues.length ?? 0;
  return (
    <TodayCard title={t('today.jira')} pill={count ? String(count) : undefined} wide>
      {news && count ? (
        <ul className="today-list">
          {news.open_issues.slice(0, SHOWN).map((issue) => (
            <li key={issue.key}>
              <span className="today-time today-key">{issue.key}</span>
              <span className="ellipsis">{issue.title}</span>
            </li>
          ))}
        </ul>
      ) : (
        <span className="today-sub">{t('today.jira_none')}</span>
      )}
    </TodayCard>
  );
}
