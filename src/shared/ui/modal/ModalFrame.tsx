// The frame of every window over the page: a dimmed, blurred pane over the whole screen and the
// dialog in the middle. Drawn straight into the page's body, because inside a section's panel the
// pane would cover only that panel. Escape closes only the topmost one, never what is under it.
import { useEffect, useRef, type ReactNode } from 'react';
import { createPortal } from 'react-dom';

const PANE = 'modal-backdrop';

interface Props {
  label: string;
  className?: string;
  onClose: () => void;
  // a click beside the dialog closes it too (not where typed text would be lost)
  closeOutside?: boolean;
  children: ReactNode;
}

export function ModalFrame({ label, className = '', onClose, closeOutside = false, children }: Props) {
  const pane = useRef<HTMLDivElement>(null);
  const dialog = useRef<HTMLDivElement>(null);
  // taken before a button's autoFocus moves it
  const before = useRef(document.activeElement);
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== 'Escape' || pane.current !== [...document.querySelectorAll(`.${PANE}`)].at(-1)) return;
      e.stopImmediatePropagation();
      onClose();
    };
    // before the section's own Escape, which listens on the way back up
    window.addEventListener('keydown', onKey, true);
    return () => window.removeEventListener('keydown', onKey, true);
  }, [onClose]);
  useEffect(() => {
    const opener = before.current;
    // a button with autoFocus has it already
    if (!dialog.current?.contains(document.activeElement)) dialog.current?.focus();
    return () => {
      if (opener instanceof HTMLElement && opener.isConnected) opener.focus();
    };
  }, []);
  return createPortal(
    <div
      className={PANE}
      ref={pane}
      onMouseDown={(e) => {
        if (closeOutside && e.target === e.currentTarget) onClose();
      }}
    >
      <div
        className={`modal card ${className}`}
        ref={dialog}
        role="dialog"
        aria-modal="true"
        aria-label={label}
        tabIndex={-1}
      >
        {children}
      </div>
    </div>,
    document.body,
  );
}
