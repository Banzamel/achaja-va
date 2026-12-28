// One message: who and when, a bubble as wide as its text (the user's dark with a thin neon
// frame on the right, Achaja's like a card on the left, the spoken part marked ♪), and a visible
// "Copy" under Achaja's answers. A notice (the bridge, Slack, Jira, mail, the calendar) is a message
// from its sender, with the text as written folded under it. Text can be selected and copied too.
import { useState, type ReactNode } from 'react';
import { copyText } from '../../../core/assistant/messages.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { copyToClipboard } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { NoticeSource } from './NoticeSource.tsx';
import { RichText } from './RichText.tsx';

const COPIED_SHOWN_MS = 1500;

interface Props {
  message: Message;
  // more actions in the line under the bubble
  children?: ReactNode;
}

export function Bubble({ message, children }: Props) {
  const t = useT();
  const [copied, setCopied] = useState(false);
  if (message.kind === 'note') return <div className="chat-note">{message.body}</div>;
  const mine = message.role === 'user';
  const notice = message.role === 'notice';
  const original = notice && message.original !== message.body ? message.original : '';
  const copy = () => {
    void copyToClipboard(copyText(message));
    setCopied(true);
    window.setTimeout(() => setCopied(false), COPIED_SHOWN_MS);
  };
  return (
    <div className={`chat-msg ${mine ? 'mine' : 'theirs'} ${notice ? 'notice' : ''}`}>
      <div className="chat-who">
        {notice ? <NoticeSource message={message} /> : t(mine ? 'chat.you' : 'chat.achaja')}
        <span className="chat-time">{message.time}</span>
      </div>
      <div className="bubble">
        {message.body ? (
          <div className="bubble-body">
            <RichText text={message.body} />
          </div>
        ) : null}
        {message.voice ? <div className="bubble-voice">♪ {message.voice}</div> : null}
        {original ? (
          <details className="bubble-original">
            <summary>{t('chat.original')}</summary>
            {original}
          </details>
        ) : null}
      </div>
      <div className="chat-actions">
        {children}
        {mine ? null : (
          <button type="button" className="copy-link" onClick={copy}>
            {copied ? `✓ ${t('chat.copied')}` : `⧉ ${t('chat.copy')}`}
          </button>
        )}
      </div>
    </div>
  );
}
