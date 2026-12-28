// The one-line box at the end of a thread: Enter sends the reply.
import { useState, type KeyboardEvent } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';

export function ThreadInput({ onSend }: { onSend: (text: string) => void }) {
  const t = useT();
  const [text, setText] = useState('');
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    const value = text.trim();
    if (e.key !== 'Enter' || !value) return;
    e.preventDefault();
    setText('');
    onSend(value);
  };
  return (
    <input
      className="thread-input"
      autoFocus
      value={text}
      placeholder={t('chat.thread_placeholder')}
      aria-label={t('chat.thread_placeholder')}
      onChange={(e) => setText(e.target.value)}
      onKeyDown={onKey}
    />
  );
}
