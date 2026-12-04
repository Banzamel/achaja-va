// "Check now" in the head of the calendar and Slack cards: both are read at once instead of at
// their interval (reading on request costs fewer tokens than reading more often); while it runs
// the button says so.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayService } from '../TodayService.ts';

export function CheckNow() {
  const t = useT();
  const service = useService(TodayService);
  useStore(service.store);
  const checking = service.checking();
  return (
    <button
      type="button"
      className="today-check"
      disabled={checking}
      title={t('today.check_tip')}
      onClick={() => void service.checkNow()}
    >
      {checking ? t('today.checking') : `↻ ${t('today.check')}`}
    </button>
  );
}
