// The folded part of a modal: one link that unfolds the longer text (scrolling when it is long)
// and folds it again, so the short summary stays the first thing read.
import { useState } from 'react';
import { useT } from '../../i18n/useT.ts';

export function ModalMore({ text }: { text: string }) {
  const t = useT();
  const [open, setOpen] = useState(false);
  return (
    <div className="modal-more">
      <button type="button" className="modal-more-toggle" aria-expanded={open} onClick={() => setOpen(!open)}>
        {open ? t('btn.fold') : t('btn.unfold')} {open ? '▴' : '▾'}
      </button>
      {open ? <div className="modal-more-text">{text}</div> : null}
    </div>
  );
}
