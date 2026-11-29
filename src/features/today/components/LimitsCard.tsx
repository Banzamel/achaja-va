// The Claude plan's limits on the Today column (wide screens only): the 5-hour window as a meter
// with its reset time, and the weekly window beside it.
import type { UsageWindow } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { TodayCard } from './TodayCard.tsx';

interface Props {
  five?: UsageWindow;
  week?: UsageWindow;
  failed: boolean;
}

function lineOf(t: ReturnType<typeof useT>, props: Props): string {
  if (props.five) {
    return t('today.limit_line', { five: Math.round(props.five.percent), week: Math.round(props.week?.percent ?? 0) });
  }
  return props.failed ? t('today.limits_none') : t('claude.loading');
}

export function LimitsCard(props: Props) {
  const { five } = props;
  const t = useT();
  const resetAt = five?.resets_at ? t('today.until', { at: clockTime(new Date(five.resets_at)) }) : undefined;
  const line = lineOf(t, props);
  return (
    <TodayCard title={t('today.limits')} pill={resetAt} tone="off" wide>
      <div className="today-meter">
        <b style={{ width: `${Math.min(100, five?.percent ?? 0)}%` }} />
      </div>
      <span className="today-sub">{line}</span>
    </TodayCard>
  );
}
