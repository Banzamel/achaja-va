// Work news of the Today column: the newest Jira and Slack items with their time, or why there
// are none (nothing new, or the news turned off), in the order of the day; a click opens an item's
// details.
import { newsInOrder } from '../../../core/today/news.ts';
import type { NewsOverview, NewsRecent } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { TodayCard } from './TodayCard.tsx';

const SHOWN = 3;

interface Props {
  news: NewsOverview | null;
  onOpen: (item: NewsRecent) => void;
}

export function NewsCard({ news, onOpen }: Props) {
  const t = useT();
  const count = news?.recent.length ?? 0;
  const empty = news?.enabled ? t('today.news_none') : t('today.news_off');
  return (
    <TodayCard title={t('today.news')} pill={count ? String(count) : undefined}>
      {news && count ? (
        <ul className="today-list">
          {newsInOrder(news.recent, SHOWN).map((item) => (
            <li key={`${item.at}${item.title}`}>
              <button type="button" className="today-row" onClick={() => onOpen(item)}>
                <span className="today-time">{clockTime(new Date(item.at * 1000))}</span>
                <span className="today-src">{item.source === 'slack' ? 'Slack' : 'Jira'}</span>
                <span className="ellipsis">{item.text || item.title}</span>
              </button>
            </li>
          ))}
        </ul>
      ) : (
        <span className="today-sub">{empty}</span>
      )}
    </TodayCard>
  );
}
