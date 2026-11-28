// One message: who and when, a bubble as wide as its text (the user's dark with a thin neon
// frame on the right, Achaja's like a card on the left, the spoken part marked ♪), and a visible
// "Copy" under Achaja's answers. Text can be selected and copied too.
import { useState } from 'react';
import { copyText } from '../../../core/assistant/messages.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { copyToClipboard } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { RichText } from './RichText.tsx';

const COPIED_SHOWN_MS = 1500;

export function Bubble({ message }: { message: Message }) {
  const t = useT();
  const [copied, setCopied] = useState(false);
  if (message.kind === 'note') return <div className="chat-note">{message.body}</div>;
  const mine = message.role === 'user';
  const copy = () => {
    void copyToClipboard(copyText(message));
    setCopied(true);
    window.setTimeout(() => setCopied(false), COPIED_SHOWN_MS);
  };
  return (
    <div className={`chat-msg ${mine ? 'mine' : 'theirs'}`}>
      <div className="chat-who">
        {mine ? t('chat.you') : t('chat.achaja')}
        <span className="chat-time">{message.time}</span>
      </div>
      <div className="bubble">
        {message.body ? (
          <div className="bubble-body">
            <RichText text={message.body} />
          </div>
        ) : null}
        {message.voice ? <div className="bubble-voice">♪ {message.voice}</div> : null}
      </div>
      {mine ? null : (
        <button type="button" className="copy-link" onClick={copy}>
          {copied ? `✓ ${t('chat.copied')}` : `⧉ ${t('chat.copy')}`}
        </button>
      )}
    </div>
  );
}
