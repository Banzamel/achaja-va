// My open Jira issues on the Today column (wide screens only): the key and title of the first few;
// a click opens an issue's details.
import type { NewsOverview } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

const SHOWN = 3;

// Not checked yet (switched on outside the work hours) is not the same as nothing open.
function emptyText(t: ReturnType<typeof useT>, news: NewsOverview | null): string {
  if (news?.enabled && !news.last_check && news.work_hours) return t('today.jira_later', { hours: news.work_hours });
  return t('today.jira_none');
}

type Issue = NewsOverview['open_issues'][number];

interface Props {
  news: NewsOverview | null;
  onOpen: (issue: Issue) => void;
}

export function JiraCard({ news, onOpen }: Props) {
  const t = useT();
  const count = news?.open_issues.length ?? 0;
  return (
    <TodayCard title={t('today.jira')} pill={count ? String(count) : undefined} wide>
      {news && count ? (
        <ul className="today-list">
          {news.open_issues.slice(0, SHOWN).map((issue) => (
            <li key={issue.key}>
              <button type="button" className="today-row" onClick={() => onOpen(issue)}>
                <span className="today-time today-key">{issue.key}</span>
                <span className="ellipsis">{issue.title}</span>
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <span className="today-sub">{emptyText(t, news)}</span>
      )}
    </TodayCard>
  );
}
