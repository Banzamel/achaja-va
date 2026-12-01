// The Claude plan's limits on the Today column (wide screens only): the 5-hour window as a meter
// with its reset time and the weekly window beside it - or, on a plan billed by money, the month's
// spend against its limit and the day it renews.
import { money, renewDay } from '../../../core/claude/format.ts';
import type { UsageWindow } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { TodayCard } from './TodayCard.tsx';

interface Props {
  five?: UsageWindow;
  week?: UsageWindow;
  spend?: UsageWindow;
  failed: boolean;
  read: boolean;
}

function lineOf(t: ReturnType<typeof useT>, props: Props): string {
  const { five, spend } = props;
  if (five) {
    return t('today.limit_line', { five: Math.round(five.percent), week: Math.round(props.week?.percent ?? 0) });
  }
  if (spend) return t('today.spend_line', { spent: money(spend.spent ?? 0), limit: money(spend.limit ?? 0) });
  if (props.failed) return t('today.limits_none');
  // a plan without time windows or a monthly limit: the reading comes back empty
  return props.read ? t('today.limits_plan') : t('claude.loading');
}

function pillOf(t: ReturnType<typeof useT>, props: Props): string | undefined {
  const { five, spend } = props;
  if (five?.resets_at) return t('today.until', { at: clockTime(new Date(five.resets_at)) });
  if (spend?.resets_at) return t('today.until', { at: renewDay(spend.resets_at) });
  return undefined;
}

export function LimitsCard(props: Props) {
  const t = useT();
  const shown = props.five ?? props.spend;
  return (
    <TodayCard title={t('today.limits')} pill={pillOf(t, props)} tone="off" wide>
      <div className="today-meter">
        <b style={{ width: `${Math.min(100, shown?.percent ?? 0)}%` }} />
      </div>
      <span className="today-sub">{lineOf(t, props)}</span>
    </TodayCard>
  );
}
