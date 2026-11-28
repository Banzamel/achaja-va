// The user's own MCP servers (.mcp.json) and the other servers Claude Code sees (plugins, other
// connectors, each with a switch): each own server with its switch, state, Log in (OAuth: Claude
// Code's /mcp dialog, answered in the Terminal panel), Edit and Remove.
import { useState } from 'react';
import { emptyServer, localRows, otherRows } from '../../../core/integrations/groups.ts';
import type { Integrations, LocalServer } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { McpServerDialog } from './McpServerDialog.tsx';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';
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
    if (await modal.confirm(t('int.remove_q', { name }), t('btn.yes'), t('btn.no')))
      await run(() => commands.mcpRemove(name));
  };
  const login = () => {
    void commands.request('keys:text:/mcp,enter');
    onStatus(t('int.login_hint'));
  };
  // What the server runs or where it lives, and how many tools it gives once connected.
  const serverHint = (server: LocalServer, tools: number) => {
    const target = server.kind === 'stdio' ? server.command : server.url;
    return tools ? `${target} · ${t('int.tools', { count: tools })}` : target;
  };
  return (
    <SetSection title={t('int.local_list')}>
      {localRows(data).map(({ server, state, tools }) => (
        <SetRow key={server.name} label={server.name} hint={serverHint(server, tools)}>
          <div className="set-inline">
            <StateBadge state={state} />
            {state === 'auth' ? (
              <Button variant="key" onClick={login}>
                {t('int.login')}
              </Button>
            ) : null}
            <Button variant="key" onClick={() => setEditing(server)}>
              {t('int.edit')}
            </Button>
            <Button variant="key" onClick={() => void remove(server.name)} aria-label={t('set.remove')}>
              ✕
            </Button>
            <Toggle
              label={server.name}
              checked={server.enabled}
              onChange={(on) => void run(() => commands.mcpEnable(server.name, on))}
            />
          </div>
        </SetRow>
      ))}
      {otherRows(data).map((other) => (
        <SetRow key={other.name} label={other.name} hint={t('int.tools', { count: other.tools })}>
          <div className="set-inline">
            <StateBadge state={other.state} />
            <Toggle
              label={other.name}
              checked={!other.off}
              onChange={(on) => void run(() => commands.connectorSwitch(other.name, !on))}
            />
          </div>
        </SetRow>
      ))}
      <div className="set-actions">
        <Button variant="key" onClick={() => setEditing(emptyServer())}>
          + {t('int.add')}
        </Button>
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
    </SetSection>
  );
}
