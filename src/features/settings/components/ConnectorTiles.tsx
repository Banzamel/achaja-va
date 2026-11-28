// The claude.ai connectors Achaja has features for, as tiles. Only claude.ai connects or removes
// them for the account ("Connect" / "⋯" open its Connectors page); Achaja can turn a connected
// one off for its own session and on again (a new session applies it). Checked again when the
// window comes back to the front.
import { useEffect, useState } from 'react';
import { knownRows } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import type { IconName } from '../../../shared/ui/Icon.tsx';
import { IntegrationTile } from './IntegrationTile.tsx';

const ICONS: Record<string, IconName> = { gmail: 'mail', calendar: 'calendar', atlassian: 'jira', slack: 'slack' };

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
  return (
    <>
      {knownRows(data.inventory.servers, data.disabled).map((r) => (
        <IntegrationTile
          key={r.key}
          icon={ICONS[r.key] ?? 'plug'}
          name={r.label}
          hint={t(`int.uses_${r.key}`)}
          state={r.state}
        >
          {r.state === 'ok' && r.server ? (
            <>
              <Button variant="key" disabled={busy === r.server} onClick={() => void toggle(r.server ?? '', true)}>
                {t('int.switch_off')}
              </Button>
              <Button
                variant="key"
                onClick={account}
                title={t('int.remove_account')}
                aria-label={t('int.remove_account')}
              >
                ⋯
              </Button>
            </>
          ) : r.state === 'off' && r.server ? (
            <Button variant="key" disabled={busy === r.server} onClick={() => void toggle(r.server ?? '', false)}>
              {t('int.switch_on')}
            </Button>
          ) : (
            <Button variant="accent" onClick={account}>
              {t('int.connect')}
            </Button>
          )}
        </IntegrationTile>
      ))}
    </>
  );
}
