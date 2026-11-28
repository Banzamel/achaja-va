// The plan as "my tasks": one row per reminder (🔔), timed command (💬) or background job (⚙)
// with when it runs next and the job's last result, a switch to pause it (or turn it back on),
// Run now and Delete; a click on the row shows the rules and the whole last report.
import { useState } from 'react';
import type { PlanRow } from '../../../core/plan/format.ts';
import { commands } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { PlanItem } from './PlanItem.tsx';

const POLL_MS = 2000;

export function PlanView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const modal = useService(ModalService);
  const [rows, setRows] = useState<PlanRow[]>([]);
  const [open, setOpen] = useState<number | null>(null);
  const [detail, setDetail] = useState('');

  usePoll(() => {
    void commands.planItems().then(setRows);
    if (open === null) return;
    void commands.planDetail(open).then((found) => {
      const [text, report] = found ?? ['', null];
      setDetail(report ? `${text}\n\n${report}` : text);
    });
  }, POLL_MS);

  const remove = async (row: PlanRow) => {
    if (!(await modal.confirm(t('plan.del_ask', { name: row.label }), t('btn.yes'), t('btn.no')))) return;
    await commands.planRemove(row.id);
    if (open === row.id) setOpen(null);
  };

  const run = async (row: PlanRow) => {
    const [name, result] = (await commands.planRun(row.id)).split('|');
    onNote(t('note.plan_started', { name, result }));
  };

  if (!rows.length)
    return (
      <div className="tab-page">
        <div className="set-empty">{t('plan.empty')}</div>
      </div>
    );

  return (
    <div className="tab-page plan-list">
      {rows.map((row) => (
        <PlanItem
          key={row.id}
          row={row}
          open={open === row.id}
          detail={detail}
          onToggle={() => setOpen(open === row.id ? null : row.id)}
          onRun={() => void run(row)}
          onRemove={() => void remove(row)}
        />
      ))}
    </div>
  );
}
