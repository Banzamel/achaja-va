// The claude.ai connectors Achaja has features for. Only claude.ai can connect them, so "Connect"
// opens its Connectors page; Achaja checks again when the window comes back to the front.
import { useEffect } from 'react';
import { knownRows } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import { commands } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { StateBadge } from './StateBadge.tsx';

export function KnownConnectors({ data, onRefresh }: { data: Integrations; onRefresh: () => void }) {
  const t = useT();
  useEffect(() => {
    window.addEventListener('focus', onRefresh);
    return () => window.removeEventListener('focus', onRefresh);
  }, [onRefresh]);
  return (
    <fieldset className="card group">
      <legend>{t('int.claude_ai')}</legend>
      <div className="muted small">{t('int.claude_ai_hint')}</div>
      {knownRows(data.inventory.servers).map((r) => (
        <div key={r.key} className="row-gap mcp-row">
          <span className="mcp-name">{r.label}</span>
          <span className="muted small grow">{t(`int.uses_${r.key}`)}</span>
          <StateBadge state={r.state} />
          {r.state === 'ok' ? (
            <span className="muted small">{t('int.tools', { count: r.tools })}</span>
          ) : (
            <Button variant="key" onClick={() => void commands.openUrl(data.connect_url)}>{t('int.connect')}</Button>
          )}
        </div>
      ))}
    </fieldset>
  );
}
