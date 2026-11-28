// The user's own MCP servers (.mcp.json): their state as Claude Code reports it, a switch, edit,
// remove, log in (OAuth servers: Claude Code's /mcp dialog in the session, answered from the
// Terminal tab) and add.
import { useState } from 'react';
import { emptyServer, localRows } from '../../../core/integrations/groups.ts';
import type { Integrations, LocalServer } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Check } from '../../../shared/ui/Check.tsx';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { McpServerDialog } from './McpServerDialog.tsx';
import { StateBadge } from './StateBadge.tsx';

interface Props {
  data: Integrations;
  onChanged: () => void;
  onStatus: (text: string) => void;
}

export function LocalServers({ data, onChanged, onStatus }: Props) {
  const t = useT();
  const modal = useService(ModalService);
  const [editing, setEditing] = useState<LocalServer | null>(null);
  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
      onStatus(t('int.restart_needed'));
      onChanged();
    } catch (e) {
      onStatus(errorMessage(e));
    }
  };
  const remove = async (name: string) => {
    if (await modal.confirm(t('int.remove_q', { name }), t('btn.yes'), t('btn.no'))) await run(() => commands.mcpRemove(name));
  };
  const login = () => {
    void commands.request('keys:text:/mcp,enter');
    onStatus(t('int.login_hint'));
  };
  const rows = localRows(data);
  return (
    <fieldset className="card group">
      <legend>{t('int.local')}</legend>
      <div className="muted small">{t('int.local_hint')}</div>
      {rows.length ? null : <div className="muted">{t('int.local_none')}</div>}
      {rows.map(({ server, state, tools }) => (
        <div key={server.name} className="row-gap mcp-row">
          <Check label={server.name} checked={server.enabled} onChange={(on) => void run(() => commands.mcpEnable(server.name, on))} />
          <span className="muted small grow">{server.kind === 'stdio' ? server.command : server.url}</span>
          <StateBadge state={state} />
          {state === 'ok' ? <span className="muted small">{t('int.tools', { count: tools })}</span> : null}
          {state === 'auth' ? <Button variant="key" onClick={login}>{t('int.login')}</Button> : null}
          <Button variant="key" onClick={() => setEditing(server)}>{t('int.edit')}</Button>
          <Button variant="key" onClick={() => void remove(server.name)}>✕</Button>
        </div>
      ))}
      <div className="row-gap">
        <Button onClick={() => setEditing(emptyServer())}>+ {t('int.add')}</Button>
      </div>
      {editing ? (
        <McpServerDialog
          server={editing}
          onDone={(saved) => {
            setEditing(null);
            if (saved) {
              onStatus(t('int.restart_needed'));
              onChanged();
            }
          }}
        />
      ) : null}
    </fieldset>
  );
}
