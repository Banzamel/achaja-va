// Quitting from the menu: asks first, then closes the listener, the hidden Claude session and
// everything in the background, and installs a downloaded update. (The window's X quits at once,
// on the native side.)
import { commands } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';

export function useQuit(): (ask: boolean) => Promise<void> {
  const t = useT();
  const modal = useService(ModalService);
  return async (ask: boolean) => {
    if (ask && !(await modal.confirm(t('quit.ask'), t('btn.yes'), t('btn.no')))) return;
    await commands.quit(false);
  };
}
