// The conversation: the prompts and answers filled by the session hooks, the notices from outside
// and notes from Achaja, each message with its thread, and the box to write in. Keeps following
// the newest message while the user is at the end.
import { useEffect, useMemo, useRef } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';
import { groupThreads } from '../../../core/assistant/threads.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { ChatInput } from './ChatInput.tsx';
import { ThreadView } from './ThreadView.tsx';

// How close to the bottom still counts as "at the end", so a few pixels off do not stop the follow.
const END_SLACK_PX = 24;

interface Props {
  messages: Message[];
  onSend: (text: string) => void;
  onReply: (thread: string, text: string) => void;
  // the Start screen has its own command bar (with the mic) under the conversation
  input?: boolean;
}

export function ChatView({ messages, onSend, onReply, input = true }: Props) {
  const t = useT();
  const threads = useMemo(() => groupThreads(messages), [messages]);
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
          threads.map((thread, i) => <ThreadView key={thread.message.id || i} thread={thread} onReply={onReply} />)
        )}
      </div>
      {input ? <ChatInput onSend={onSend} /> : null}
    </div>
  );
}
