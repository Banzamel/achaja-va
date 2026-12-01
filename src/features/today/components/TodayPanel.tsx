// The Today column, laid out as in the approved design: work news, the next calendar event and
// the day's timeline (plan, events, deadlines, limits, quiet hours) always; on wide screens also
// my Jira issues, the Claude limit, important mail and the agents at work (two columns).
import { MONTHLY_SPEND } from '../../../core/claude/format.ts';
import { timeline } from '../../../core/today/timeline.ts';
import { todayPlan } from '../../../core/today/today.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { isoDay } from '../clock.ts';
import { useDetails } from '../hooks/useDetails.ts';
import { TodayService, type TodayState } from '../TodayService.ts';
import { EventCard } from './EventCard.tsx';
import { JiraCard } from './JiraCard.tsx';
import { LimitsCard } from './LimitsCard.tsx';
import { NewsCard } from './NewsCard.tsx';
import { TimelineCard } from './TimelineCard.tsx';
import { TodayCard } from './TodayCard.tsx';

const POLL_MS = 5000;
// Refreshed once a minute while shown.
const REFRESH_MS = 60_000;
// The narrow column must fit without scrolling, so the timeline stays short.
const TIMELINE_LENGTH = 6;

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
  usePoll(() => {
    if (Date.now() - service.store.get().loadedAt > REFRESH_MS) void service.refresh();
  }, POLL_MS);

  const now = new Date();
  const day = useDayTimeline(today, now);
  const details = useDetails();
  const sources = {
    events: today.phone?.events_today ?? [],
    plan: todayPlan(today.plan, now),
    due: (today.news?.open_issues ?? []).filter((issue) => issue.due === isoDay(now)),
  };
  const five = today.usage.find((usage) => usage.key === 'five_hour');
  const week = today.usage.find((usage) => usage.key === 'seven_day');
  const spend = today.usage.find((usage) => usage.key === MONTHLY_SPEND);
  const working = today.agents.filter((agent) => agent.working);
  const important = today.phone?.mail_important ?? 0;
  const agentsText = working.length
    ? working.map((agent) => `${agent.name} · ${agent.minutes} min`).join(', ')
    : t('today.agents_none');

  return (
    <aside className="shell-today" aria-label={t('today.title')}>
      <NewsCard news={today.news} onOpen={details.showNews} />
      <EventCard
        events={today.phone?.upcoming ?? []}
        status={today.phone?.calendar_status ?? ''}
        now={now}
        onOpen={(event) => void details.showEvent(event)}
      />
      <TimelineCard items={day} onOpen={(item) => details.showPoint(item, sources)} />
      <JiraCard news={today.news} onOpen={details.showIssue} />
      <LimitsCard five={five} week={week} spend={spend} failed={today.usageFailed} read={today.usageRead} />
      <TodayCard title={t('today.mail')} pill={important ? t('today.important', { count: important }) : undefined} wide>
        <span className="today-sub">{important ? t('today.mail_some') : t('today.mail_none')}</span>
      </TodayCard>
      <TodayCard title={t('today.agents')} pill={working.length ? String(working.length) : undefined} wide>
        <span className="today-sub ellipsis">{agentsText}</span>
      </TodayCard>
    </aside>
  );
}
