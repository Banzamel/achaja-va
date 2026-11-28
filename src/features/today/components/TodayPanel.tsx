// The Today column, laid out as in the approved design: work news, the next calendar event and
// the day's timeline (plan, events, deadlines, limits, quiet hours) always; on wide screens also my Jira issues, the Claude limit, important
// mail and the agents at work (two columns). Refreshed every minute while shown.
import { timeline } from '../../../core/today/timeline.ts';
import { todayPlan } from '../../../core/today/today.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { TodayService } from '../TodayService.ts';
import { TodayCard } from './TodayCard.tsx';

const hm = (d: Date) => `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;

export function TodayPanel() {
  const t = useT();
  const { lang } = useTranslator();
  const svc = useService(TodayService);
  const s = useStore(svc.store);
  usePoll(() => {
    if (Date.now() - svc.store.get().loadedAt > 60_000) void svc.refresh();
  }, 5000);
  const now = new Date();
  const news = s.news;
  const plan = todayPlan(s.plan, now);
  const event = s.phone?.next_event ?? null;
  const eventStart = event ? new Date(event.start) : null;
  const inMin = eventStart ? Math.max(0, Math.round((eventStart.getTime() - now.getTime()) / 60000)) : 0;
  const five = s.usage.find((w) => w.key === 'five_hour');
  const week = s.usage.find((w) => w.key === 'seven_day');
  const working = s.agents.filter((a) => a.working);
  const loc = lang === 'en' ? 'en-GB' : 'pl-PL';
  const todayIso = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, '0')}-${String(now.getDate()).padStart(2, '0')}`;
  const day = timeline(
    {
      now,
      morningAt: news?.morning ? news.morning_at : null,
      events: s.phone?.events_today ?? [],
      plan,
      dueToday: (news?.open_issues ?? []).filter((i) => i.due === todayIso),
      limitReset: five?.resets_at ?? null,
      quietFrom: news?.quiet_from ?? '',
    },
    {
      now: t('today.now'),
      morning: t('not.morning'),
      limit: t('today.limit_reset'),
      quiet: t('not.quiet_hours'),
      due: t('today.due_today'),
    },
    6,
  );
  return (
    <aside className="shell-today" aria-label={t('today.title')}>
      <TodayCard title={t('today.news')} pill={news?.recent.length ? String(news.recent.length) : undefined}>
        {news?.recent.length ? (
          <ul className="today-list">
            {news.recent.slice(0, 3).map((r) => (
              <li key={`${r.at}${r.title}`}>
                <span className="today-time">{hm(new Date(r.at * 1000))}</span>
                <span className="today-src">{r.source === 'slack' ? 'Slack' : 'Jira'}</span>
                <span className="ellipsis">{r.text || r.title}</span>
              </li>
            ))}
          </ul>
        ) : (
          <span className="today-sub">{news?.enabled ? t('today.news_none') : t('today.news_off')}</span>
        )}
      </TodayCard>
      <TodayCard title={t('today.calendar')} pill={event ? t('today.in_min', { min: inMin }) : undefined} tone="warn">
        {event && eventStart ? (
          <>
            <div className="today-big ellipsis">{event.title}</div>
            <div className="today-sub">
              {eventStart.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' })}
              {event.location ? ` · ${event.location}` : ''}
            </div>
          </>
        ) : (
          <span className="today-sub">{t('today.no_event')}</span>
        )}
      </TodayCard>
      <TodayCard title={t('today.timeline')}>
        <ol className="tl">
          {day.map((i, n) => (
            <li key={`${i.time}${i.title}${n}`} className={i.now ? 'now' : ''}>
              <time>{i.time}</time>
              <span className="tl-pt" />
              <span className="tl-text">
                <b className="ellipsis">{i.title}</b>
                {i.sub ? <small className="ellipsis">{i.sub}</small> : null}
              </span>
            </li>
          ))}
        </ol>
      </TodayCard>
      <TodayCard
        title={t('today.jira')}
        pill={news?.open_issues.length ? String(news.open_issues.length) : undefined}
        wide
      >
        {news?.open_issues.length ? (
          <ul className="today-list">
            {news.open_issues.slice(0, 3).map((i) => (
              <li key={i.key}>
                <span className="today-time today-key">{i.key}</span>
                <span className="ellipsis">{i.title}</span>
              </li>
            ))}
          </ul>
        ) : (
          <span className="today-sub">{t('today.jira_none')}</span>
        )}
      </TodayCard>
      <TodayCard
        title={t('today.limits')}
        pill={five?.resets_at ? t('today.until', { at: hm(new Date(five.resets_at)) }) : undefined}
        tone="off"
        wide
      >
        <div className="today-meter">
          <b style={{ width: `${Math.min(100, five?.percent ?? 0)}%` }} />
        </div>
        <span className="today-sub">
          {five
            ? t('today.limit_line', { five: Math.round(five.percent), week: Math.round(week?.percent ?? 0) })
            : t('claude.loading')}
        </span>
      </TodayCard>
      <TodayCard
        title={t('today.mail')}
        pill={s.phone?.mail_important ? t('today.important', { count: s.phone.mail_important }) : undefined}
        wide
      >
        <span className="today-sub">{s.phone?.mail_important ? t('today.mail_some') : t('today.mail_none')}</span>
      </TodayCard>
      <TodayCard title={t('today.agents')} pill={working.length ? String(working.length) : undefined} wide>
        <span className="today-sub ellipsis">
          {working.length ? working.map((a) => `${a.name} · ${a.minutes} min`).join(', ') : t('today.agents_none')}
        </span>
      </TodayCard>
    </aside>
  );
}
