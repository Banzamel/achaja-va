// "Your day" under the sections: what is seen at one glance without reading - the day as a bar
// with the meetings and the next one, the Claude limits as rings, and the agents at work (in the
// IT profile) as pulsing chips. Each part opens where its details are.
import { MONTHLY_SPEND, renewDay } from '../../../core/claude/format.ts';
import type { UsageWindow } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AssistantService } from '../../assistant/index.ts';
import { LookService } from '../../look/index.ts';
import { clockTime } from '../clock.ts';
import { TodayService } from '../TodayService.ts';
import { DayBarView } from './DayBarView.tsx';
import { UsageRing } from './UsageRing.tsx';

function untilOf(t: ReturnType<typeof useT>, usage: UsageWindow): string {
  if (!usage.resets_at) return '';
  const at = usage.key === MONTHLY_SPEND ? renewDay(usage.resets_at) : clockTime(new Date(usage.resets_at));
  return t('today.until', { at });
}

function Limits({ usage }: { usage: UsageWindow[] }) {
  const t = useT();
  const five = usage.find((item) => item.key === 'five_hour');
  const week = usage.find((item) => item.key === 'seven_day');
  const spend = usage.find((item) => item.key === MONTHLY_SPEND);
  const rings: [UsageWindow, string][] = [];
  if (five) rings.push([five, t('glance.five')]);
  if (week) rings.push([week, t('glance.week')]);
  if (!rings.length && spend) rings.push([spend, t('glance.month')]);
  if (!rings.length) return null;
  return (
    <div className="glance-rings">
      {rings.map(([item, label]) => (
        <UsageRing key={item.key} percent={item.percent} label={label} until={untilOf(t, item)} />
      ))}
    </div>
  );
}

export function DayGlance() {
  const t = useT();
  const today = useStore(useService(TodayService).store);
  const service = useService(TodayService);
  const assistant = useService(AssistantService);
  const { look } = useStore(useService(LookService).store);
  const technical = (look?.profile ?? 'it') === 'it';
  const working = today.agents.filter((agent) => agent.working);
  return (
    <section className="day-glance glass" aria-label={t('glance.title')}>
      <h2 className="glance-title">{t('glance.title')}</h2>
      <DayBarView
        events={today.phone?.events_today ?? []}
        hours={today.news?.work_hours ?? ''}
        now={new Date()}
        onOpen={() => service.showTab('calendar')}
      />
      <Limits usage={today.usage} />
      {technical ? (
        <button type="button" className="glance-agents" onClick={() => assistant.setTab('agents')}>
          {working.length ? (
            working.map((agent) => (
              <span key={agent.name} className="agent-chip">
                <i />
                {agent.name} · {agent.minutes} min
              </span>
            ))
          ) : (
            <span className="agent-chip idle">{t('today.agents_none')}</span>
          )}
        </button>
      ) : null}
    </section>
  );
}
