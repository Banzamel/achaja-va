// The claude.ai connectors Achaja has features for, as tiles. Only claude.ai connects or removes
// them for the account ("Connect" / "⋯" open its Connectors page); Achaja can turn a connected
// one off for its own session and on again (a new session applies it). Checked again when the
// window comes back to the front.
import { useEffect, useState } from 'react';
import { knownRows, type KnownRow } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import type { IconName } from '../../../shared/ui/Icon.tsx';
import { IntegrationTile } from './IntegrationTile.tsx';

const ICONS: Record<string, IconName> = {
  gmail: 'mail',
  calendar: 'calendar',
  atlassian: 'jira',
  slack: 'slack',
  figma: 'figma',
};

interface Props {
  data: Integrations;
  onRefresh: () => void;
  onStatus: (text: string) => void;
}

export function ConnectorTiles({ data, onRefresh, onStatus }: Props) {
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

  // Connected: switch off for Achaja, or "⋯" to the account page; switched off: back on;
  // otherwise only claude.ai can connect it.
  const buttons = (row: KnownRow) => {
    const server = row.server;
    if (row.state === 'ok' && server)
      return (
        <>
          <Button variant="key" disabled={busy === server} onClick={() => void toggle(server, true)}>
            {t('int.switch_off')}
          </Button>
          <Button variant="key" onClick={account} title={t('int.remove_account')} aria-label={t('int.remove_account')}>
            ⋯
          </Button>
        </>
      );
    if (row.state === 'off' && server)
      return (
        <Button variant="key" disabled={busy === server} onClick={() => void toggle(server, false)}>
          {t('int.switch_on')}
        </Button>
      );
    return (
      <Button variant="accent" onClick={account}>
        {t('int.connect')}
      </Button>
    );
  };

  return (
    <>
      {knownRows(data.inventory.servers, data.disabled).map((row) => (
        <IntegrationTile
          key={row.key}
          icon={ICONS[row.key] ?? 'plug'}
          name={row.label}
          hint={t(`int.uses_${row.key}`)}
          state={row.state}
        >
          {buttons(row)}
        </IntegrationTile>
      ))}
    </>
  );
}
