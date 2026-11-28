// Token statistics of the Claude tab: today and the last 7 days (runs, tokens, estimated cost,
// response time), the 14-day cost trend, the split by kind and by model, and the most
// expensive sessions, jobs and agents of the week.
import { secondsText, tokensText, usdText } from '../../../core/claude/stats.ts';
import type { StatTotals, TokenStats } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { DayBars } from './DayBars.tsx';
import { StatTable } from './StatTable.tsx';

function Period({ title, totals }: { title: string; totals: StatTotals }) {
  const t = useT();
  const { tokens } = totals;
  const cacheWrite = tokens.cache_5m + tokens.cache_1h;
  const total = tokens.input + tokens.output + tokens.cache_read + cacheWrite;
  const breakdown = `in ${tokens.input} · out ${tokens.output} · cache read ${tokens.cache_read} · cache write ${cacheWrite}`;
  return (
    <div className="stat-period">
      <div className="card-title">{title}</div>
      <div className="stat-tiles">
        <div className="stat-tile">
          <span className="muted small">{t('stats.runs')}</span>
          <b>{totals.count}</b>
          {totals.errors ? <span className="small stat-bad">{t('stats.errors', { count: totals.errors })}</span> : null}
        </div>
        <div className="stat-tile" title={breakdown}>
          <span className="muted small">{t('stats.tokens')}</span>
          <b>{tokensText(total)}</b>
          <span className="muted small">out {tokensText(tokens.output)}</span>
        </div>
        <div className="stat-tile">
          <span className="muted small">{t('stats.cost')}</span>
          <b>{usdText(totals.cost)}</b>
        </div>
        <div className="stat-tile">
          <span className="muted small">{t('stats.time')}</span>
          <b>{secondsText(totals.avg_ms)}</b>
          <span className="muted small">p90 {secondsText(totals.p90_ms)}</span>
        </div>
      </div>
    </div>
  );
}

export function StatsPanel({ stats }: { stats: TokenStats | null }) {
  const t = useT();
  if (!stats) return <div className="muted small">{t('claude.loading')}</div>;
  if (!stats.days.some((day) => day.count > 0)) return <div className="muted small">{t('stats.empty')}</div>;
  const kind = (key: string) => t(`stats.kind_${key}`);
  return (
    <div className="column stats">
      <Period title={t('stats.today')} totals={stats.today} />
      <Period title={t('stats.week')} totals={stats.week} />
      <div className="card-title">{t('stats.trend')}</div>
      <DayBars days={stats.days} />
      <StatTable title={t('stats.by_kind')} rows={stats.kinds.map((row) => ({ ...row, key: kind(row.key) }))} />
      <StatTable title={t('stats.by_model')} rows={stats.models} />
      <div className="card-title">{t('stats.top')}</div>
      {stats.top.map((top) => (
        <div key={`${top.kind}:${top.session || top.name}`} className="stat-top">
          <span className="grow ellipsis">
            {kind(top.kind)}
            {top.name ? `: ${top.name}` : ''} <span className="muted small">×{top.count}</span>
          </span>
          <span className="muted small">{tokensText(top.tokens)}</span>
          <b>{usdText(top.cost)}</b>
        </div>
      ))}
      {stats.retries ? <div className="muted small">{t('stats.retries', { count: stats.retries })}</div> : null}
      <div className="muted small">{t('stats.note')}</div>
    </div>
  );
}
