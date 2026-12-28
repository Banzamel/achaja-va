// A message of the conversation with its thread: a link under the bubble unfolds the replies and
// the box to write one. The main conversation only shows how many there are.
import { useState } from 'react';
import type { Thread } from '../../../core/assistant/threads.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon } from '../../../shared/ui/Icon.tsx';
import { Bubble } from './Bubble.tsx';
import { ThreadInput } from './ThreadInput.tsx';

const LINK_ICON_SIZE = 13;

interface Props {
  thread: Thread;
  onReply: (thread: string, text: string) => void;
}

export function ThreadView({ thread, onReply }: Props) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const { message, replies } = thread;
  const { id } = message;
  // notes and messages from before threads existed have nothing to hang a reply on
  if (message.kind === 'note' || !id) return <Bubble message={message} />;
  const label = replies.length ? t('chat.replies', { count: replies.length }) : t('chat.reply');
  return (
    <>
      <Bubble message={message}>
        <button type="button" className="copy-link" aria-expanded={open} onClick={() => setOpen(!open)}>
          <Icon name="chat" size={LINK_ICON_SIZE} />
          {label}
        </button>
      </Bubble>
      {open ? (
        <div className="thread">
          {replies.map((reply, i) => (
            <Bubble key={reply.id || i} message={reply} />
          ))}
          <ThreadInput onSend={(text) => onReply(id, text)} />
        </div>
      ) : null}
    </>
  );
}
