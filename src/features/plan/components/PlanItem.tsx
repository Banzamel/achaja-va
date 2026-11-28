// One task of the Plan tab: its icon, name and when it runs next (or that it is paused), Run now
// for a job, Delete, the on/off switch, and the opened row's rules and last report.
import { planIcon, planWhen, type PlanRow } from '../../../core/plan/format.ts';
import { commands } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';

const pad = (value: number) => String(value).padStart(2, '0');

// "DD.MM HH:MM" of a Unix time in seconds.
function dayAndTime(seconds: number): string {
  const date = new Date(seconds * 1000);
  return `${pad(date.getDate())}.${pad(date.getMonth() + 1)} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
}

interface PlanItemProps {
  row: PlanRow;
  open: boolean;
  detail: string;
  onToggle: () => void;
  onRun: () => void;
  onRemove: () => void;
}

export function PlanItem({ row, open, detail, onToggle, onRun, onRemove }: PlanItemProps) {
  const t = useT();
  const paused = row.paused_until !== null;

  // paused_until: null = active, 0 = paused until turned back on, otherwise the time it resumes.
  const when = () => {
    if (row.paused_until === 0) return t('plan.paused');
    if (row.paused_until) return t('plan.paused_until', { at: dayAndTime(row.paused_until) });
    return planWhen(row);
  };

  return (
    <div className={`plan-item ${paused ? 'paused' : ''} ${open ? 'open' : ''}`}>
      <button type="button" className="plan-main" onClick={onToggle}>
        <span className="plan-icon">{planIcon(row.kind)}</span>
        <span className="plan-text">
          <b className="ellipsis">{row.label}</b>
          <small className="ellipsis">
            {when()}
            {row.last ? ` · ${row.last}` : ''}
          </small>
        </span>
      </button>
      <div className="set-inline">
        {row.kind === 'job' ? (
          <Button variant="key" onClick={onRun} title={t('btn.run_now')} aria-label={t('btn.run_now')}>
            ▶
          </Button>
        ) : null}
        <Button variant="key" onClick={onRemove} title={t('btn.delete')} aria-label={t('btn.delete')}>
          ✕
        </Button>
        <Toggle label={t('plan.active')} checked={!paused} onChange={(on) => void commands.planPause(row.id, !on)} />
      </div>
      {open ? <pre className="plan-detail">{detail || '…'}</pre> : null}
    </div>
  );
}
