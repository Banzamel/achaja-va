// Talking to one agent: which of its conversations to continue (the last one by default), a message
// that goes straight to it - it works on it in the background like on any order - and the
// conversation opened in a terminal, to type to the agent directly.
import { useState } from 'react';
import { shortDate } from '../../../core/claude/format.ts';
import { commands, errorMessage, type AgentConversation } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';

interface Props {
  name: string;
  working: boolean;
  conversations: AgentConversation[];
  onNote: (text: string) => void;
}

export function AgentTalk({ name, working, conversations, onNote }: Props) {
  const t = useT();
  const [session, setSession] = useState('');
  const [text, setText] = useState('');
  const chosen = session || conversations[0]?.id || '';

  const send = async () => {
    const message = text.trim();
    if (!message) return;
    try {
      await commands.agentSend(name, message, chosen || null);
      setText('');
      onNote(t('agents.sent', { name }));
    } catch (error) {
      onNote(errorMessage(error));
    }
  };

  const openConsole = () =>
    void commands.agentConsole(name, chosen || null).catch((error: unknown) => onNote(errorMessage(error)));

  const label = (conversation: AgentConversation, i: number) =>
    `${i + 1}. ${shortDate(conversation.last)} · ${conversation.first}`;

  return (
    <div className="agent-talk">
      <div className="agent-talk-row">
        <label htmlFor="agent-session">{t('agents.conversation')}</label>
        <select id="agent-session" className="input select" value={chosen} onChange={(e) => setSession(e.target.value)}>
          {conversations.map((conversation, i) => (
            <option key={conversation.id} value={conversation.id}>
              {label(conversation, i)}
            </option>
          ))}
          <option value="new">{t('agents.new_conversation')}</option>
        </select>
        <Button variant="key" disabled={chosen === 'new'} onClick={openConsole}>
          {t('agents.console')}
        </Button>
      </div>
      <div className="agent-talk-row">
        <input
          className="input"
          value={text}
          placeholder={working ? t('agents.busy') : t('agents.write', { name })}
          aria-label={t('agents.write', { name })}
          disabled={working}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={(e) => e.key === 'Enter' && void send()}
        />
        <Button variant="accent" disabled={working || !text.trim()} onClick={() => void send()}>
          {t('btn.send')}
        </Button>
      </div>
    </div>
  );
}
