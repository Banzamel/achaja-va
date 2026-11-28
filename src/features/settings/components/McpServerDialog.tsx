// One of the user's own MCP servers: a name, http / sse with an address and headers, or stdio with
// a command, arguments and environment. Saved into .mcp.json at once (secrets apart).
import { useState } from 'react';
import { joinArgs, splitArgs } from '../../../core/integrations/groups.ts';
import type { LocalKind, LocalServer } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Check } from '../../../shared/ui/Check.tsx';
import { Field } from '../../../shared/ui/Field.tsx';
import { SelectField } from '../../../shared/ui/SelectField.tsx';
import { PairsEditor } from './PairsEditor.tsx';

interface Props {
  server: LocalServer;
  onDone: (saved: boolean) => void;
}

const KINDS: LocalKind[] = ['http', 'sse', 'stdio'];

export function McpServerDialog({ server, onDone }: Props) {
  const t = useT();
  const [draft, setDraft] = useState(server);
  const [args, setArgs] = useState(joinArgs(server.args));
  const [status, setStatus] = useState('');
  const set = (patch: Partial<LocalServer>) => setDraft((current) => ({ ...current, ...patch }));
  const save = async () => {
    try {
      await commands.mcpSave({ ...draft, args: splitArgs(args) }, server.name || null);
      onDone(true);
    } catch (e) {
      setStatus(errorMessage(e));
    }
  };
  const stdio = draft.kind === 'stdio';
  return (
    <div className="modal-backdrop">
      <div className="modal card wide" role="dialog">
        <div className="card-title">
          {server.name ? t('int.edit_title', { name: server.name }) : t('int.add_title')}
        </div>
        <div className="page-grid">
          <Field label={t('int.name')} value={draft.name} placeholder="jira-local" onChange={(name) => set({ name })} />
          <SelectField
            label={t('int.kind')}
            value={draft.kind}
            options={KINDS.map((kind) => ({ value: kind, label: t(`int.kind_${kind}`) }))}
            onChange={(kind) => set({ kind: kind as LocalKind })}
          />
          {stdio ? (
            <Field
              label={t('int.command')}
              value={draft.command}
              placeholder="npx"
              onChange={(command) => set({ command })}
            />
          ) : null}
          {stdio ? (
            <Field label={t('int.args')} value={args} placeholder="-y @scope/server" onChange={setArgs} />
          ) : null}
          {stdio ? null : (
            <div className="span2">
              <Field
                label={t('int.url')}
                value={draft.url}
                placeholder="https://…/mcp"
                onChange={(url) => set({ url })}
              />
            </div>
          )}
        </div>
        {stdio ? (
          <PairsEditor label={t('int.env')} pairs={draft.env} onChange={(env) => set({ env })} />
        ) : (
          <PairsEditor label={t('int.headers')} pairs={draft.headers} onChange={(headers) => set({ headers })} />
        )}
        <Check label={t('int.enabled')} checked={draft.enabled} onChange={(enabled) => set({ enabled })} />
        <pre className="muted status">{status}</pre>
        <div className="modal-buttons">
          <span className="grow" />
          <Button variant="accent" onClick={() => void save()}>
            {t('btn.ok')}
          </Button>
          <Button onClick={() => onDone(false)}>{t('set.cancel')}</Button>
        </div>
      </div>
    </div>
  );
}
