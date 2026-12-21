// The conversation: the prompts and answers filled by the session hooks, notes from Achaja, and
// the box to write in. Keeps following the newest message while the user is at the end.
import { useEffect, useRef } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { Bubble } from './Bubble.tsx';
import { ChatInput } from './ChatInput.tsx';

// How close to the bottom still counts as "at the end", so a few pixels off do not stop the follow.
const END_SLACK_PX = 24;

interface Props {
  messages: Message[];
  onSend: (text: string) => void;
  // the Start screen has its own command bar (with the mic) under the conversation
  input?: boolean;
}

export function ChatView({ messages, onSend, input = true }: Props) {
  const t = useT();
  const box = useRef<HTMLDivElement>(null);
  const atEnd = useRef(true);
  useEffect(() => {
    const list = box.current;
    if (list && atEnd.current) list.scrollTop = list.scrollHeight;
  }, [messages]);
  const onScroll = () => {
    const list = box.current;
    if (list) atEnd.current = list.scrollTop + list.clientHeight >= list.scrollHeight - END_SLACK_PX;
  };
  return (
    <div className="tab-page chat">
      <div className="chat-list" ref={box} onScroll={onScroll}>
        {messages.length === 0 ? (
          <div className="chat-empty">
            <div className="chat-empty-title">{t('chat.empty_title')}</div>
            <div>{t('chat.empty')}</div>
          </div>
        ) : (
          messages.map((message, i) => <Bubble key={i} message={message} />)
        )}
      </div>
      {input ? <ChatInput onSend={onSend} /> : null}
    </div>
  );
}
