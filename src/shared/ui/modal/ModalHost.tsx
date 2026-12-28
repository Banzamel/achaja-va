// Draws the current question of the ModalService; Escape answers "no". Of a text with several
// lines (an event, an issue) the first one is the title.
import { useService, useStore } from '../../hooks/services.tsx';
import { Button } from '../Button.tsx';
import { ModalFrame } from './ModalFrame.tsx';
import { ModalMore } from './ModalMore.tsx';
import { DISMISSED, ModalService } from './ModalService.ts';

export function ModalHost() {
  const modal = useService(ModalService);
  const state = useStore(modal.store);
  if (!state.open) return null;
  const [first, ...rest] = state.text.split('\n');
  const title = rest.length ? first : '';
  return (
    <ModalFrame label={first} className={state.more ? 'wide' : ''} onClose={() => modal.answer(DISMISSED)}>
      {title ? <div className="card-title">{title}</div> : null}
      <p className="modal-text">{title ? rest.join('\n').trim() : state.text}</p>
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
    </ModalFrame>
  );
}
