// The Today column as tabs: Waiting for you (what needs an answer, the rest of Slack folded under
// it), the week's calendar (today as the day's timeline), my Jira issues and today's important
// mail. One list is open at a time and fills the column; the badges tell what is in the others.
// The Claude limits and the agents at work are in "Your day" under the sections.
import { useEffect, type ReactNode } from 'react';
import { buildQueue } from '../../../core/today/queue.ts';
import { tabBadges, type TodayTab } from '../../../core/today/tabs.ts';
import { timeline } from '../../../core/today/timeline.ts';
import { todayPlan } from '../../../core/today/today.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { AssistantService } from '../../assistant/index.ts';
import { isoDay } from '../clock.ts';
import { useDetails } from '../hooks/useDetails.ts';
import { useDone } from '../hooks/useDone.ts';
import { TodayService, type TodayState } from '../TodayService.ts';
import { JiraCard } from './JiraCard.tsx';
import { MailCard } from './MailCard.tsx';
import { TodayTabs } from './TodayTabs.tsx';
import { WaitingCard } from './WaitingCard.tsx';
import { WeekCard } from './WeekCard.tsx';

const POLL_MS = 5000;
// Refreshed once a minute while shown; every few seconds for a while after "Check now".
const REFRESH_MS = 60_000;
const CHECKING_REFRESH_MS = 10_000;
// Today's part of the week calendar: the hours around now (the card scrolls past that).
const TIMELINE_LENGTH = 10;

function useDayTimeline(today: TodayState, now: Date) {
  const t = useT();
  const news = today.news;
  const fiveHour = today.usage.find((usage) => usage.key === 'five_hour');
  return timeline(
    {
      now,
      morningAt: news?.morning ? news.morning_at : null,
      events: today.phone?.events_today ?? [],
      plan: todayPlan(today.plan, now),
      dueToday: (news?.open_issues ?? []).filter((issue) => issue.due === isoDay(now)),
      limitReset: fiveHour?.resets_at ?? null,
      quietFrom: news?.quiet_from ?? '',
    },
    {
      now: t('today.now'),
      morning: t('not.morning'),
      limit: t('today.limit_reset'),
      quiet: t('not.quiet_hours'),
      due: t('today.due_today'),
    },
    TIMELINE_LENGTH,
  );
}

export function TodayPanel() {
  const t = useT();
  const service = useService(TodayService);
  const today = useStore(service.store);
  const assistant = useService(AssistantService);
  const { key } = useStore(assistant.store);
  usePoll(() => {
    const every = service.checking() ? CHECKING_REFRESH_MS : REFRESH_MS;
    if (Date.now() - service.store.get().loadedAt > every) void service.refresh();
  }, POLL_MS);

  const now = new Date();
  const day = useDayTimeline(today, now);
  const details = useDetails();
  const { done, markDone } = useDone();
  const events = today.phone?.events_today ?? [];
  const issues = today.news?.open_issues ?? [];
  const sources = {
    events,
    plan: todayPlan(today.plan, now),
    due: issues.filter((issue) => issue.due === isoDay(now)),
  };
  const queue = buildQueue(
    {
      approval: key === 'wait' || key === 'dialog',
      recent: today.news?.recent ?? [],
      waiting: today.news?.waiting ?? [],
      now,
    },
    done,
  );
  const badges = tabBadges({ queue, eventsToday: events, issues, mail: today.phone?.mail_today ?? [], now });
  const openIds = badges[today.tab].ids.join('\n');
  useEffect(() => service.markSeen(today.tab, openIds ? openIds.split('\n') : []), [service, today.tab, openIds]);

  const panes: Record<TodayTab, () => ReactNode> = {
    waiting: () => (
      <WaitingCard
        news={today.news}
        items={queue}
        onDone={markDone}
        onAsk={details.askNews}
        onTerminal={() => assistant.setTab('term')}
      />
    ),
    calendar: () => (
      <WeekCard
        week={today.phone?.week ?? []}
        todayEvents={events}
        timeline={day}
        issues={issues}
        status={today.phone?.calendar_status ?? ''}
        now={now}
        onEvent={(event) => void details.showEvent(event)}
        onPoint={(item) => details.showPoint(item, sources)}
        onIssue={(issue) => void details.showIssue(issue)}
      />
    ),
    jira: () => <JiraCard news={today.news} onOpen={details.showIssue} />,
    mail: () => <MailCard phone={today.phone} />,
  };

  return (
    <aside className="shell-today today-tabbed" aria-label={t('today.title')}>
      <TodayTabs tab={today.tab} badges={badges} seen={today.seen} onTab={(tab) => service.showTab(tab)} />
      <div className="today-pane" role="tabpanel" key={today.tab}>
        {panes[today.tab]()}
      </div>
    </aside>
  );
}
