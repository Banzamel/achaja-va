// The claude.ai connectors Achaja has features for. Only claude.ai connects or removes them for
// the account ("Connect" / "Remove from account" open its Connectors page); Achaja can switch a
// connected one off for its own session and on again (a new session applies it). The state is
// checked again when the window comes back to the front.
import { useEffect, useState } from 'react';
import { knownRows } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { StateBadge } from './StateBadge.tsx';

interface Props {
  data: Integrations;
  onRefresh: () => void;
  onStatus: (text: string) => void;
}

export function KnownConnectors({ data, onRefresh, onStatus }: Props) {
  const t = useT();
  const [busy, setBusy] = useState('');
  useEffect(() => {
    window.addEventListener('focus', onRefresh);
    return () => window.removeEventListener('focus', onRefresh);
  }, [onRefresh]);
  const toggle = async (server: string, off: boolean) => {
    setBusy(server);
    try {
      await commands.connectorSwitch(server, off);
      onStatus(t('int.restart_needed'));
      onRefresh();
    } catch (e) {
      onStatus(errorMessage(e));
    } finally {
      setBusy('');
    }
  };
  const account = () => void commands.openUrl(data.connect_url);
  return (
    <fieldset className="card group">
      <legend>{t('int.claude_ai')}</legend>
      <div className="muted small">{t('int.claude_ai_hint')}</div>
      {knownRows(data.inventory.servers, data.disabled).map((r) => (
        <div key={r.key} className="row-gap mcp-row">
          <span className="mcp-name">{r.label}</span>
          <span className="muted small grow">{t(`int.uses_${r.key}`)}</span>
          <StateBadge state={r.state} />
          {r.state === 'ok' && r.server ? (
            <>
              <Button variant="key" disabled={busy === r.server} onClick={() => void toggle(r.server ?? '', true)}>{t('int.switch_off')}</Button>
              <Button variant="key" onClick={account}>{t('int.remove_account')}</Button>
            </>
          ) : r.state === 'off' && r.server ? (
            <Button variant="key" disabled={busy === r.server} onClick={() => void toggle(r.server ?? '', false)}>{t('int.switch_on')}</Button>
          ) : (
            <Button variant="key" onClick={account}>{t('int.connect')}</Button>
          )}
        </div>
      ))}
    </fieldset>
  );
}
