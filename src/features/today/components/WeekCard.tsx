// The calendar of the Today column: yesterday, today and five days ahead as a strip of days, and
// under it the chosen day - today as the day's timeline with "now", another day as its events and Jira
// deadlines. Events with a call link have a join button; "in N min" when the next one is soon.
import { useState } from 'react';
import type { TimelineItem } from '../../../core/today/timeline.ts';
import { calendarDays, minutesToNext, titled } from '../../../core/today/week.ts';
import type { CalendarEvent, JiraIssue } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { DayAgenda } from './DayAgenda.tsx';
import { TodayCard } from './TodayCard.tsx';
import { TodayTimeline } from './TodayTimeline.tsx';
import { WeekStrip } from './WeekStrip.tsx';

// The "in N min" pill only for an event within the next two hours.
const SOON_MINUTES = 120;

interface Props {
  week: CalendarEvent[];
  // today's events as the timeline points to them, and the timeline itself
  todayEvents: CalendarEvent[];
  timeline: TimelineItem[];
  issues: JiraIssue[];
  // the calendar connector as the last reading saw it ("connected", "needs-auth", ...)
  status: string;
  now: Date;
  onEvent: (event: CalendarEvent) => void;
  onPoint: (item: TimelineItem) => void;
  onIssue: (issue: JiraIssue) => void;
}

export function WeekCard(props: Props) {
  const t = useT();
  const { lang } = useTranslator();
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const [picked, setPicked] = useState('');
  const events = props.week.filter(titled);
  const days = calendarDays(props.now, events, props.issues);
  const today = days.find((day) => day.today);
  // a day that has left the strip (picked yesterday) falls back to today
  const chosen = days.find((day) => day.iso === picked) ?? today ?? days[0];
  const soon = minutesToNext(events, props.now, SOON_MINUTES);
  const pill = soon === null ? undefined : t('today.in_min', { min: soon });
  const short = (date: Date) => date.toLocaleDateString(locale, { day: 'numeric', month: 'numeric' });
  const title = `${t('today.calendar')} · ${short(days[0].date)}–${short(days[days.length - 1].date)}`;
  const offline = props.status !== '' && props.status !== 'connected';

  return (
    <TodayCard title={title} pill={pill} tone="warn" span className="week-card">
      <WeekStrip days={days} chosen={chosen.iso} locale={locale} onChoose={setPicked} />
      {offline ? <p className="today-sub week-empty">{t('today.cal_off')}</p> : null}
      {chosen.today ? (
        <TodayTimeline items={props.timeline} events={props.todayEvents} onOpen={props.onPoint} />
      ) : (
        <DayAgenda events={chosen.events} due={chosen.due} onEvent={props.onEvent} onIssue={props.onIssue} />
      )}
    </TodayCard>
  );
}
