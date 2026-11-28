// One setting: its name and an optional one-line explanation on the left, the control on the
// right - the same column for every row, so a page reads top to bottom.
import type { ReactNode } from 'react';

interface Props {
  label: string;
  hint?: string;
  children: ReactNode;
  disabled?: boolean;
}

export function SetRow({ label, hint, children, disabled }: Props) {
  return (
    <div className={`set-row ${disabled ? 'disabled' : ''}`}>
      <div className="set-label">
        <span>{label}</span>
        {hint ? <small>{hint}</small> : null}
      </div>
      <div className="set-control">{children}</div>
    </div>
  );
}
