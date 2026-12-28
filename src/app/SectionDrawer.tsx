// A section (Terminal, Agents, Plan, Claude, Log, Settings) as a panel sliding in from the right
// over the stage, which stays behind a dimmed pane; the sections on the left stay in front of it, to
// switch between them. No status head here: Achaja's state lives on the main screen only. Esc, ✕
// or a click on the pane goes back to the conversation.
import { useEffect, type ReactNode } from 'react';
import { useT } from '../shared/i18n/useT.ts';

interface Props {
  title: string | null;
  wide: boolean;
  onClose: () => void;
  children: ReactNode;
}

export function SectionDrawer({ title, wide, onClose, children }: Props) {
  const t = useT();
  const open = title !== null;
  useEffect(() => {
    if (!open) return;
    const key = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, [open, onClose]);
  return (
    <>
      {open ? <div className="drawer-pane" aria-hidden="true" onMouseDown={onClose} /> : null}
      <aside
        className={`section-drawer glass ${open ? 'open' : ''} ${wide ? 'wide' : ''}`}
        aria-hidden={!open}
        aria-label={title ?? ''}
      >
        <div className="drawer-head">
          <span className="drawer-title">{title}</span>
          <button type="button" className="drawer-close" onClick={onClose} aria-label={t('btn.close')}>
            ✕
          </button>
        </div>
        <div className="section-body">{open ? children : null}</div>
      </aside>
    </>
  );
}
