// The Jira tab of the Today column: issues where someone mentioned me (marked @), then my open
// issues - the key as a chip coloured by its project, so each project is told apart at a glance -
// and the title; a click opens an issue's details.
import type { JiraIssue, NewsOverview } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { hueOf } from '../../../core/today/hue.ts';
import { TodayCard } from './TodayCard.tsx';

// Not checked yet (switched on outside the work hours) is not the same as nothing open.
function emptyText(t: ReturnType<typeof useT>, news: NewsOverview | null): string {
  if (news?.enabled && !news.last_check && news.work_hours) return t('today.jira_later', { hours: news.work_hours });
  return t('today.jira_none');
}

interface Props {
  news: NewsOverview | null;
  onOpen: (issue: JiraIssue) => void;
}

export function JiraCard({ news, onOpen }: Props) {
  const t = useT();
  const count = news?.open_issues.length ?? 0;
  return (
    <TodayCard title={t('today.jira')} pill={count ? String(count) : undefined}>
      {news && count ? (
        <ul className="today-list today-scroll">
          {news.open_issues.map((issue) => (
            <li key={issue.key}>
              <button type="button" className="today-row" onClick={() => onOpen(issue)}>
                <span className="jira-key" style={{ ['--key-hue' as string]: hueOf(issue.key.split('-')[0]) }}>
                  {issue.key}
                </span>
                {issue.mention_by ? (
                  <span className="today-src" title={t('det.mentioned')}>
                    @
                  </span>
                ) : null}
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
