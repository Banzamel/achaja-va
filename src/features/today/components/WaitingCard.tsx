// The first card of the Today column: "Waiting for you" (core/today/queue.ts) - what needs an
// answer, each with a ready proposal - and under it the rest of Slack, folded, so no message is
// shown twice. "Check now" reads Slack and Jira at once.
import { useState } from 'react';
import { buildQueue, needsAnswer, type QueueItem } from '../../../core/today/queue.ts';
import { commands, type NewsOverview, type NewsRecent } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { useDone } from '../hooks/useDone.ts';
import { CheckNow } from './CheckNow.tsx';
import { QueueRow, type QueueAction } from './QueueRow.tsx';
import { SlackMessage } from './SlackMessage.tsx';
import { TodayCard } from './TodayCard.tsx';

const OTHERS_SHOWN = 6;

interface Props {
  news: NewsOverview | null;
  // Claude waits for a yes in the Terminal
  approval: boolean;
  onAsk: (item: NewsRecent) => void;
  onTerminal: () => void;
}

const ask = (text: string) => void commands.request(`type:${text}`);

function useActions(onTerminal: () => void) {
  const t = useT();
  const open = (label: string, url: string): QueueAction[] =>
    url ? [{ label, run: () => void commands.openUrl(url) }] : [];
  return (item: QueueItem): QueueAction[] => {
    const words = { who: item.who, text: item.text, suggestion: item.suggestion };
    if (item.kind === 'approval') return [{ label: t('queue.open_terminal'), main: true, run: onTerminal }];
    if (item.kind === 'slack') {
      const reply = { label: t('queue.reply'), main: true, run: () => ask(t('queue.ask_reply', words)) };
      return [reply, ...open('Slack', item.url)];
    }
    const summary = { label: t('queue.summary'), main: true, run: () => ask(t('queue.ask_issue', words)) };
    return [summary, ...open('Jira', item.url)];
  };
}

export function WaitingCard({ news, approval, onAsk, onTerminal }: Props) {
  const t = useT();
  const { done, markDone } = useDone();
  const [open, setOpen] = useState('');
  const [showOthers, setShowOthers] = useState(false);
  const actionsOf = useActions(onTerminal);
  const items = buildQueue(
    { approval, recent: news?.recent ?? [], waiting: news?.waiting ?? [], now: new Date() },
    done,
  );
  const others = (news?.recent ?? [])
    .filter((item) => item.source === 'slack' && !needsAnswer(item))
    .sort((a, b) => b.at - a.at)
    .slice(0, OTHERS_SHOWN);
  const empty = news?.enabled ? t('queue.empty') : t('today.news_off');
  const toggle = (id: string) => setOpen(open === id ? '' : id);

  return (
    <TodayCard
      title={t('queue.title')}
      pill={items.length ? String(items.length) : undefined}
      action={<CheckNow />}
      span
    >
      {items.length ? (
        <ul className="queue-list">
          {items.map((item) => (
            <QueueRow
              key={item.id}
              item={item}
              open={open === item.id}
              actions={actionsOf(item)}
              onToggle={() => toggle(item.id)}
              onDone={() => markDone(item.id)}
            />
          ))}
        </ul>
      ) : (
        <span className="today-sub">{empty}</span>
      )}
      {others.length ? (
        <button
          type="button"
          className="queue-more"
          aria-expanded={showOthers}
          onClick={() => setShowOthers(!showOthers)}
        >
          {t('queue.other_slack', { count: others.length })} {showOthers ? '▾' : '▸'}
        </button>
      ) : null}
      {showOthers ? (
        <ul className="slack-list">
          {others.map((item) => (
            <SlackMessage
              key={`${item.at}${item.title}`}
              item={item}
              open={open === `${item.at}${item.title}`}
              onToggle={() => toggle(`${item.at}${item.title}`)}
              onAsk={() => onAsk(item)}
            />
          ))}
        </ul>
      ) : null}
    </TodayCard>
  );
}
