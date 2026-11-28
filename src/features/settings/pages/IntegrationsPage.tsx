// Integrations on one screen: a tile for each claude.ai connector, the mail accounts, Home
// Assistant and the user's own MCP servers; the details of the last three open in their own small
// window. Connector and server changes need a new session - the button appears when they do.
import { useCallback, useState } from 'react';
import { localRows, type State } from '../../../core/integrations/groups.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { ConnectorTiles } from '../components/ConnectorTiles.tsx';
import { HomeAssistant } from '../components/HomeAssistant.tsx';
import { IntegrationTile } from '../components/IntegrationTile.tsx';
import { LocalServers } from '../components/LocalServers.tsx';
import { MailAccounts } from '../components/MailAccounts.tsx';
import { SetDialog } from '../components/SetDialog.tsx';
import { useIntegrations } from '../hooks/useIntegrations.ts';
import { SettingsService } from '../SettingsService.ts';

type Detail = 'mail' | 'ha' | 'mcp' | null;

export function IntegrationsPage() {
  const t = useT();
  const { form } = useStore(useService(SettingsService).store);
  const { data, busy, error, reload } = useIntegrations();
  const [status, setStatus] = useState('');
  const [detail, setDetail] = useState<Detail>(null);
  const refresh = useCallback(() => void reload(true), [reload]);
  const close = useCallback(() => setDetail(null), []);
  if (!form) return null;
  const accounts = form.mail.accounts.length;
  const ha = form.ha.enabled && !!form.ha.url;
  // Turned on without an address yet: it still needs setting up, like a server waiting for a login.
  let haState: State = 'absent';
  if (ha) haState = 'ok';
  else if (form.ha.enabled) haState = 'auth';
  const own = data ? localRows(data) : [];
  const hint = busy ? t('int.loading') : t('int.claude_ai_hint');
  const restart = () => {
    void commands.sessionRestart();
    setStatus(t('int.restarted'));
  };
  return (
    <div className="set-page wide">
      <div className="int-bar">
        <span className="grow muted">{status || error || hint}</span>
        {status === t('int.restart_needed') ? (
          <Button variant="accent" onClick={restart}>
            {t('int.restart')}
          </Button>
        ) : null}
        <Button variant="key" onClick={refresh} disabled={busy}>
          {t('btn.refresh')}
        </Button>
      </div>
      <div className="int-grid">
        {data ? <ConnectorTiles data={data} onRefresh={refresh} onStatus={setStatus} /> : null}
        <IntegrationTile
          icon="mail"
          name={t('con.mail')}
          hint={t('con.mail_sort_hint')}
          state={accounts ? 'ok' : 'absent'}
          stateText={accounts ? t('int.accounts', { count: accounts }) : undefined}
        >
          <Button variant={accounts ? 'key' : 'accent'} onClick={() => setDetail('mail')}>
            {accounts ? t('int.manage') : t('set.add')}
          </Button>
        </IntegrationTile>
        <IntegrationTile icon="home" name="Home Assistant" hint={t('int.uses_ha')} state={haState}>
          <Button variant={ha ? 'key' : 'accent'} onClick={() => setDetail('ha')}>
            {ha ? t('int.manage') : t('int.connect')}
          </Button>
        </IntegrationTile>
        <IntegrationTile
          icon="plug"
          name={t('int.local')}
          hint={t('int.uses_mcp')}
          state={own.length ? 'ok' : 'absent'}
          stateText={own.length ? t('int.servers', { count: own.length }) : t('int.none')}
        >
          <Button variant="key" onClick={() => setDetail('mcp')}>
            {own.length ? t('int.manage') : t('int.add')}
          </Button>
        </IntegrationTile>
      </div>
      {detail === 'mail' ? (
        <SetDialog title={t('con.mail')} onClose={close}>
          <MailAccounts />
        </SetDialog>
      ) : null}
      {detail === 'ha' ? (
        <SetDialog title="Home Assistant" onClose={close}>
          <HomeAssistant />
        </SetDialog>
      ) : null}
      {detail === 'mcp' && data ? (
        <SetDialog title={t('int.local')} onClose={close}>
          <LocalServers data={data} onChanged={refresh} onStatus={setStatus} />
        </SetDialog>
      ) : null}
    </div>
  );
}
