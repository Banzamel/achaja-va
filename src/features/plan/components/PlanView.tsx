// The plan as "my tasks": one row per reminder (🔔), timed command (💬) or background job (⚙)
// with when it runs next and the job's last result, a switch to pause it (or turn it back on),
// Run now and Delete; a click on the row shows the rules and the whole last report.
import { useState } from 'react';
import { planIcon, planWhen, type PlanRow } from '../../../core/plan/format.ts';
import { commands } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { Toggle } from '../../../shared/ui/Toggle.tsx';

const hm = (ts: number) => {
  const d = new Date(ts * 1000);
  const p = (n: number) => String(n).padStart(2, '0');
  return `${p(d.getDate())}.${p(d.getMonth() + 1)} ${p(d.getHours())}:${p(d.getMinutes())}`;
};

export function PlanView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const modal = useService(ModalService);
  const [rows, setRows] = useState<PlanRow[]>([]);
  const [open, setOpen] = useState<number | null>(null);
  const [detail, setDetail] = useState('');
  usePoll(() => {
    void commands.planItems().then(setRows);
    if (open === null) return;
    void commands.planDetail(open).then((d) => {
      const [text, report] = d ?? ['', null];
      setDetail(report ? `${text}\n\n${report}` : text);
    });
  }, 2000);
  const remove = async (r: PlanRow) => {
    if (!(await modal.confirm(t('plan.del_ask', { name: r.label }), t('btn.yes'), t('btn.no')))) return;
    await commands.planRemove(r.id);
    if (open === r.id) setOpen(null);
  };
  const run = async (r: PlanRow) => {
    const [name, result] = (await commands.planRun(r.id)).split('|');
    onNote(t('note.plan_started', { name, result }));
  };
  const when = (r: PlanRow) => {
    if (r.paused_until === 0) return t('plan.paused');
    if (r.paused_until) return t('plan.paused_until', { at: hm(r.paused_until) });
    return planWhen(r);
  };
  if (!rows.length)
    return (
      <div className="tab-page">
        <div className="set-empty">{t('plan.empty')}</div>
      </div>
    );
  return (
    <div className="tab-page plan-list">
      {rows.map((r) => (
        <div
          key={r.id}
          className={`plan-item ${r.paused_until !== null ? 'paused' : ''} ${open === r.id ? 'open' : ''}`}
        >
          <button type="button" className="plan-main" onClick={() => setOpen(open === r.id ? null : r.id)}>
            <span className="plan-icon">{planIcon(r.kind)}</span>
            <span className="plan-text">
              <b className="ellipsis">{r.label}</b>
              <small className="ellipsis">
                {when(r)}
                {r.last ? ` · ${r.last}` : ''}
              </small>
            </span>
          </button>
          <div className="set-inline">
            {r.kind === 'job' ? (
              <Button variant="key" onClick={() => void run(r)} title={t('btn.run_now')} aria-label={t('btn.run_now')}>
                ▶
              </Button>
            ) : null}
            <Button variant="key" onClick={() => void remove(r)} title={t('btn.delete')} aria-label={t('btn.delete')}>
              ✕
            </Button>
            <Toggle
              label={t('plan.active')}
              checked={r.paused_until === null}
              onChange={(on) => void commands.planPause(r.id, !on)}
            />
          </div>
          {open === r.id ? <pre className="plan-detail">{detail || '…'}</pre> : null}
        </div>
      ))}
    </div>
  );
}
