// "Waiting for you" on the Start screen: what needs the user now, from Claude's questions, Slack,
// Jira, the calendar and the mail, each with what to do about it (core/today/queue.ts).
import { buildQueue, type QueueItem } from '../../../core/today/queue.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AssistantService } from '../../assistant/index.ts';
import { TodayService } from '../../today/index.ts';
import { useDone } from '../hooks/useDone.ts';
import { QueueRow, type QueueAction } from './QueueRow.tsx';

export function WaitingQueue() {
  const t = useT();
  const assistant = useService(AssistantService);
  const { key } = useStore(assistant.store);
  const { news, phone } = useStore(useService(TodayService).store);
  const { done, markDone } = useDone();
  const items = buildQueue(
    {
      approval: key === 'wait' || key === 'dialog',
      recent: news?.recent ?? [],
      waiting: news?.waiting ?? [],
      issues: news?.open_issues ?? [],
      events: phone?.events_today ?? [],
      mail: phone?.mail_today ?? [],
      now: new Date(),
    },
    done,
  );
  const ask = (text: string) => assistant.request(`type:${text}`);
  const open = (label: string, url: string): QueueAction[] =>
    url ? [{ label, run: () => void commands.openUrl(url) }] : [];

  const actionsOf = (item: QueueItem): QueueAction[] => {
    const words = { title: item.title, detail: item.detail, suggestion: item.suggestion };
    switch (item.kind) {
      case 'approval':
        return [{ label: t('queue.open_terminal'), run: () => assistant.setTab('term') }];
      case 'slack':
        return [{ label: t('queue.reply'), run: () => ask(t('queue.ask_reply', words)) }, ...open('Slack', item.url)];
      case 'jira':
        return [{ label: t('queue.summary'), run: () => ask(t('queue.ask_issue', words)) }, ...open('Jira', item.url)];
      case 'meeting':
        return open(t('queue.join'), item.url);
      default:
        return [{ label: t('queue.ask'), run: () => ask(t('queue.ask_mail', words)) }];
    }
  };

  return (
    <section className="queue" aria-labelledby="queue-title">
      <div className="queue-head">
        <h2 id="queue-title">{t('queue.title')}</h2>
        <span className="muted">{items.length ? t('queue.sub') : t('queue.empty')}</span>
      </div>
      {items.length ? (
        <ul className="queue-list glass">
          {items.map((item) => (
            <QueueRow key={item.id} item={item} actions={actionsOf(item)} onDone={() => markDone(item.id)} />
          ))}
        </ul>
      ) : null}
    </section>
  );
}
