// Slack in the Today column: the newest messages for me (direct messages, mentions, important
// channels), newest on top, each with who and where and the short summary; a click unfolds the
// message as written with its links, "Open in Slack" and "Ask Achaja".
import { useState, type ReactNode } from 'react';
import type { NewsOverview, NewsRecent } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { SlackMessage } from './SlackMessage.tsx';
import { TodayCard } from './TodayCard.tsx';

const SHOWN = 5;

interface Props {
  news: NewsOverview | null;
  onAsk: (item: NewsRecent) => void;
  action?: ReactNode;
}

function emptyText(t: ReturnType<typeof useT>, news: NewsOverview | null): string {
  if (!news?.enabled) return t('today.news_off');
  if (!news.slack) return t('today.slack_off');
  return t('today.slack_none');
}

export function SlackCard({ news, onAsk, action }: Props) {
  const t = useT();
  const [open, setOpen] = useState('');
  const messages = (news?.recent ?? [])
    .filter((item) => item.source === 'slack')
    .sort((a, b) => b.at - a.at)
    .slice(0, SHOWN);
  const keyOf = (item: NewsRecent) => `${item.at}${item.title}`;

  return (
    <TodayCard title="Slack" pill={messages.length ? String(messages.length) : undefined} action={action} span>
      {messages.length ? (
        <ul className="slack-list">
          {messages.map((item) => (
            <SlackMessage
              key={keyOf(item)}
              item={item}
              open={open === keyOf(item)}
              onToggle={() => setOpen(open === keyOf(item) ? '' : keyOf(item))}
              onAsk={() => onAsk(item)}
            />
          ))}
        </ul>
      ) : (
        <span className="today-sub">{emptyText(t, news)}</span>
      )}
    </TodayCard>
  );
}
