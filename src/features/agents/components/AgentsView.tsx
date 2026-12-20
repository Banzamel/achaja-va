// Agents: the list on top (working ones first, green), the selected agent's live progress and
// final report below, Stop for a working one and Remove for a finished one, and under it the
// way to talk to the agent: its conversations, a message straight to it, its terminal.
import { useState } from 'react';
import { shortDate } from '../../../core/claude/format.ts';
import { commands, type AgentConversation, type AgentRow } from '../../../platform/index.ts';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { TextPanel } from '../../../shared/ui/TextPanel.tsx';
import { AgentTalk } from './AgentTalk.tsx';

const POLL_MS = 1000;

export function AgentsView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const [rows, setRows] = useState<AgentRow[]>([]);
  const [selected, setSelected] = useState<string | null>(null);
  const [log, setLog] = useState('');
  const [conversations, setConversations] = useState<AgentConversation[]>([]);
  const name = selected ?? rows[0]?.name ?? null;
  const row = rows.find((agent) => agent.name === name);

  usePoll(() => {
    void commands.agentsList().then(setRows);
    if (!name) return;
    void commands.agentLog(name).then(([text]) => setLog(text));
    void commands.agentConversations(name).then(setConversations);
  }, POLL_MS);

  const action = async () => {
    if (!row) return;
    if (row.working) {
      onNote(t('note.agent_stopping', { name: row.name }));
      await commands.agentStop(row.name);
    } else {
      await commands.agentRemove(row.name);
      setSelected(null);
    }
  };

  const listLabel = (agent: AgentRow) =>
    agent.working
      ? `●  ${agent.name}  · ${t('agents.working', { min: agent.minutes })}`
      : `✓  ${agent.name}  · ${t('agents.finished', { when: shortDate(agent.finished_at) })}`;

  let status = '';
  if (row?.working) status = `● ${t('agents.working', { min: row.minutes })}`;
  else if (row) status = t('agents.done');

  return (
    <div className="tab-page">
      <div className="card list-card">
        {rows.length === 0 ? <div className="muted pad">{t('agents.none')}</div> : null}
        {rows.map((agent) => (
          <button
            type="button"
            key={agent.name}
            className={`list-row ${agent.name === name ? 'selected' : ''} ${agent.working ? 'working' : ''}`}
            onClick={() => setSelected(agent.name)}
          >
            {listLabel(agent)}
          </button>
        ))}
      </div>
      <div className="card grow-card column">
        <div className="card-head">
          <span className="card-title">{name ?? t('agents.pick')}</span>
          <span className={row?.working ? 'green' : 'muted'}>{status}</span>
          <span className="grow" />
          <Button variant="key" disabled={!row} onClick={() => void action()}>
            {row?.working ? t('agents.stop') : t('agents.remove')}
          </Button>
        </div>
        <TextPanel text={name ? log : t('agents.none')} mono className="term" />
        {row ? (
          <AgentTalk
            key={row.name}
            name={row.name}
            working={row.working}
            conversations={conversations}
            onNote={onNote}
          />
        ) : null}
      </div>
    </div>
  );
}
