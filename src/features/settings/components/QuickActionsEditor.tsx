// The quick commands under the conversation: a name and either the sentence sent to Achaja (as if
// said) or one of the window's own actions (pause listening, show the console). At most eight.
import type { QuickAction } from '../../../core/look/look.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';

interface Props {
  actions: QuickAction[];
  onChange: (a: QuickAction[]) => void;
}

const KINDS: QuickAction['kind'][] = ['say', 'pause', 'console'];

export function QuickActionsEditor({ actions, onChange }: Props) {
  const t = useT();
  const set = (i: number, patch: Partial<QuickAction>) => onChange(actions.map((a, j) => (j === i ? { ...a, ...patch } : a)));
  const move = (i: number, d: number) => {
    const next = [...actions];
    const [a] = next.splice(i, 1);
    next.splice(Math.max(0, Math.min(next.length, i + d)), 0, a);
    onChange(next);
  };
  return (
    <div className="column-gap">
      {actions.map((a, i) => (
        <div key={i} className="row-gap pair-row">
          <input className="input" placeholder={t('look.q_label')} value={a.label} onChange={(e) => set(i, { label: e.target.value })} />
          <select className="input select narrow" value={a.kind} onChange={(e) => set(i, { kind: e.target.value as QuickAction['kind'] })}>
            {KINDS.map((k) => <option key={k} value={k}>{t(`look.q_${k}`)}</option>)}
          </select>
          {a.kind === 'say' ? <input className="input grow" placeholder={t('look.q_text')} value={a.text} onChange={(e) => set(i, { text: e.target.value })} /> : <span className="grow" />}
          <Button variant="key" onClick={() => move(i, -1)}>↑</Button>
          <Button variant="key" onClick={() => move(i, 1)}>↓</Button>
          <Button variant="key" onClick={() => onChange(actions.filter((_, j) => j !== i))}>✕</Button>
        </div>
      ))}
      {actions.length < 8 ? (
        <div className="row-gap"><Button onClick={() => onChange([...actions, { label: '', kind: 'say', text: '' }])}>+ {t('look.q_add')}</Button></div>
      ) : null}
    </div>
  );
}
