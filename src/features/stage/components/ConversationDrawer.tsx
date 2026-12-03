// The whole conversation, sliding in from the right over the stage (Esc or ✕ closes it) - the
// stage itself shows only the last few lines. New conversation clears Claude's context from here too.
import { useEffect } from 'react';
import type { Message } from '../../../core/assistant/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { ChatView } from '../../chat/index.ts';

interface Props {
  open: boolean;
  messages: Message[];
  onSend: (text: string) => void;
  onNew: () => void;
  onClose: () => void;
}

export function ConversationDrawer({ open, messages, onSend, onNew, onClose }: Props) {
  const t = useT();
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') onClose();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, onClose]);
  return (
    <aside className={`drawer glass ${open ? 'open' : ''}`} aria-hidden={!open} aria-label={t('tab.chat')}>
      <div className="drawer-head">
        <span className="drawer-title">{t('tab.chat')}</span>
        <button type="button" className="drawer-new" onClick={onNew} title={t('stage.new_tip')}>
          ＋ {t('menu.new')}
        </button>
        <button type="button" className="drawer-close" onClick={onClose} aria-label={t('btn.close')}>
          ✕
        </button>
      </div>
      {open ? <ChatView messages={messages} onSend={onSend} /> : null}
    </aside>
  );
}
