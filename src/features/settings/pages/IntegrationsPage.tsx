// Integrations: everything Claude Code can reach through MCP, built from what the account
// actually has - the claude.ai connectors Achaja uses, the user's own servers, the rest - and the
// options of the features that need them (work news). Server changes are saved at once and take
// effect in a new session; the options are saved with the form.
import { useCallback, useState } from 'react';
import { otherServers, stateOf } from '../../../core/integrations/groups.ts';
import { commands } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { KnownConnectors } from '../components/KnownConnectors.tsx';
import { LocalServers } from '../components/LocalServers.tsx';
import { StateBadge } from '../components/StateBadge.tsx';
import { WorkNews } from '../components/WorkNews.tsx';
import { useIntegrations } from '../hooks/useIntegrations.ts';

export function IntegrationsPage() {
  const t = useT();
  const { data, busy, error, reload } = useIntegrations();
  const [status, setStatus] = useState('');
  const refresh = useCallback(() => void reload(true), [reload]);
  const restart = () => {
    void commands.sessionRestart();
    setStatus(t('int.restarted'));
  };
  if (!data) return <div className="muted">{error || t('int.loading')}</div>;
  const others = otherServers(data);
  return (
    <div className="column-gap">
      <div className="row-gap">
        <span className="muted small grow">{busy ? t('int.loading') : status || error}</span>
        <Button variant="key" onClick={refresh}>{t('btn.refresh')}</Button>
        <Button variant="key" onClick={restart}>{t('int.restart')}</Button>
      </div>
      <KnownConnectors data={data} onRefresh={refresh} onStatus={setStatus} />
      <WorkNews data={data} />
      <LocalServers data={data} onChanged={refresh} onStatus={setStatus} />
      {others.length ? (
        <fieldset className="card group">
          <legend>{t('int.other')}</legend>
          {others.map((s) => (
            <div key={s.name} className="row-gap mcp-row">
              <span className="mcp-name grow">{s.name}</span>
              <StateBadge state={stateOf(s.status)} />
              <span className="muted small">{t('int.tools', { count: s.tools.length })}</span>
            </div>
          ))}
        </fieldset>
      ) : null}
    </div>
  );
}
