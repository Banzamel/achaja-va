// "Check now" (at the end of the Today tabs): both are read at once instead of at
// their interval (reading on request costs fewer tokens than reading more often); while it runs
// the button says so.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayService } from '../TodayService.ts';

// "compact" is the round arrow at the end of the Today tabs, turning while the reading runs.
export function CheckNow({ compact = false }: { compact?: boolean }) {
  const t = useT();
  const service = useService(TodayService);
  useStore(service.store);
  const checking = service.checking();
  const label = checking ? t('today.checking') : t('today.check');
  return (
    <button
      type="button"
      className={`today-check ${compact ? 'compact' : ''} ${checking ? 'checking' : ''}`}
      disabled={checking}
      title={`${label} - ${t('today.check_tip')}`}
      aria-label={label}
      onClick={() => void service.checkNow()}
    >
      {compact ? <span aria-hidden="true">↻</span> : `↻ ${label}`}
    </button>
  );
}
