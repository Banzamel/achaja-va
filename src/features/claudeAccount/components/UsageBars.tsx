// One bar per usage window of the plan: the name, the percent (on a plan billed by money also the
// dollars spent of the limit) and when it resets.
import { money, resetText, usageColor, windowLabel } from '../../../core/claude/format.ts';
import type { UsageWindow } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function UsageBars({ windows, lang }: { windows: UsageWindow[]; lang: string }) {
  const t = useT();

  const amount = (usage: UsageWindow): string => {
    if (usage.spent == null || !usage.limit) return '';
    return `${t('today.spend_line', { spent: money(usage.spent), limit: money(usage.limit) })} · `;
  };

  return (
    <div className="usage">
      {windows.map((usage) => {
        const pct = Math.max(0, Math.min(100, usage.percent));
        return (
          <div key={usage.key} className="usage-row">
            <div className="usage-head">
              <span className="usage-name">{windowLabel(usage.key, lang)}</span>
              <span className="muted small">
                {amount(usage)}
                {pct.toFixed(0)}% {resetText(usage.resets_at, lang, new Date())}
              </span>
            </div>
            <div className="usage-track">
              <div className={`usage-fill ${usageColor(pct)}`} style={{ width: `${Math.max(pct, 1)}%` }} />
            </div>
          </div>
        );
      })}
    </div>
  );
}
