// A small window over the settings for the details of one integration (mail accounts, Home
// Assistant, own MCP servers), so the pages themselves stay short. Esc or ✕ closes it.
import { useEffect, type ReactNode } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';

export function SetDialog({ title, onClose, children }: { title: string; onClose: () => void; children: ReactNode }) {
  const t = useT();
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);
  return (
    <div className="modal-backdrop" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div className="modal card set-dialog" role="dialog" aria-label={title}>
        <div className="drawer-head">
          <span className="drawer-title">{title}</span>
          <button type="button" className="drawer-close" onClick={onClose} aria-label={t('btn.close')}>
            ✕
          </button>
        </div>
        <div className="set-dialog-body">{children}</div>
      </div>
    </div>
  );
}
