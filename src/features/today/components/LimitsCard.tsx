// The Claude plan's limits on the Today column (wide screens only): the 5-hour window as a meter
// with its reset time, and the weekly window beside it.
import type { UsageWindow } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { TodayCard } from './TodayCard.tsx';

export function LimitsCard({ five, week }: { five?: UsageWindow; week?: UsageWindow }) {
  const t = useT();
  const resetAt = five?.resets_at ? t('today.until', { at: clockTime(new Date(five.resets_at)) }) : undefined;
  const line = five
    ? t('today.limit_line', { five: Math.round(five.percent), week: Math.round(week?.percent ?? 0) })
    : t('claude.loading');
  return (
    <TodayCard title={t('today.limits')} pill={resetAt} tone="off" wide>
      <div className="today-meter">
        <b style={{ width: `${Math.min(100, five?.percent ?? 0)}%` }} />
      </div>
      <span className="today-sub">{line}</span>
    </TodayCard>
  );
}
