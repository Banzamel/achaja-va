// Draws the current question of the ModalService; Escape answers "no".
import { useEffect } from 'react';
import { useService, useStore } from '../../hooks/services.tsx';
import { Button } from '../Button.tsx';
import { ModalMore } from './ModalMore.tsx';
import { DISMISSED, ModalService } from './ModalService.ts';

export function ModalHost() {
  const modal = useService(ModalService);
  const state = useStore(modal.store);
  useEffect(() => {
    if (!state.open) return undefined;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') modal.answer(DISMISSED);
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [state.open, modal]);
  if (!state.open) return null;
  return (
    <div className="modal-backdrop">
      <div className={`modal card ${state.more ? 'wide' : ''}`} role="dialog">
        <p className="modal-text">{state.text}</p>
        {state.more ? <ModalMore key={state.text} text={state.more} /> : null}
        <div className="modal-buttons">
          {state.buttons.map((button) => (
            <Button
              key={button.value + button.label}
              variant={button.accent ? 'accent' : 'normal'}
              onClick={() => modal.answer(button.value)}
              autoFocus={button.accent}
            >
              {button.label}
            </Button>
          ))}
        </div>
      </div>
    </div>
  );
}
