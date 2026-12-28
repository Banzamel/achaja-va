// A small window over the settings for the details of one integration (mail accounts, Home
// Assistant, own MCP servers), so the pages themselves stay short. Esc, ✕ or a click beside it
// closes it.
import type { ReactNode } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalFrame } from '../../../shared/ui/modal/ModalFrame.tsx';

export function SetDialog({ title, onClose, children }: { title: string; onClose: () => void; children: ReactNode }) {
  const t = useT();
  return (
    <ModalFrame label={title} className="set-dialog" onClose={onClose} closeOutside>
      <div className="drawer-head">
        <span className="drawer-title">{title}</span>
        <button type="button" className="drawer-close" onClick={onClose} aria-label={t('btn.close')}>
          ✕
        </button>
      </div>
      <div className="set-dialog-body">{children}</div>
    </ModalFrame>
  );
}
