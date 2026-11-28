// The Integrations page's data: the servers Claude Code reports (cached ten minutes natively unless
// refreshed) and the user's own servers; reloaded after every change.
import { useCallback, useEffect, useState } from 'react';
import type { Integrations } from '../../../core/integrations/types.ts';
import { commands, errorMessage } from '../../../platform/index.ts';

export function useIntegrations() {
  const [data, setData] = useState<Integrations | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const reload = useCallback(async (refresh: boolean) => {
    setBusy(true);
    try {
      setData(await commands.integrations(refresh));
      setError('');
    } catch (e) {
      setError(errorMessage(e));
    } finally {
      setBusy(false);
    }
  }, []);
  useEffect(() => {
    void reload(false);
  }, [reload]);
  return { data, busy, error, reload };
}
