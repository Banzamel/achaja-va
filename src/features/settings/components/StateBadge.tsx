// A server's state as a coloured dot and a word: connected, needs logging in, off, error, absent.
import type { State } from '../../../core/integrations/groups.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function StateBadge({ state }: { state: State }) {
  const t = useT();
  return (
    <span className={`small mcp-state mcp-${state}`}>
      {state === 'ok' ? '●' : '○'} {t(`int.state_${state}`)}
    </span>
  );
}
