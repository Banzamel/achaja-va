// General · the Most: a shared folder (synced or on the network) through which this Achaja talks
// to the user's other installs - another Claude account or organization. The messages stay hidden;
// the top bar only says whether something new is being read.
import type { BridgeForm } from '../../../core/settings/types.ts';
import { pickFolder } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function BridgeSection() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const bridge = form.bridge;
  const set = (patch: Partial<BridgeForm>) =>
    service.update((settings) => ({ ...settings, bridge: { ...settings.bridge, ...patch } }));
  const pick = async () => {
    const folder = await pickFolder();
    if (folder) set({ folder });
  };
  return (
    <SetSection
      title={t('br.title')}
      aside={<Toggle label={t('br.on')} checked={bridge.enabled} onChange={(enabled) => set({ enabled })} />}
    >
      <div className="set-empty">{t('br.hint')}</div>
      {bridge.enabled ? (
        <>
          <SetRow label={t('br.folder')} hint={bridge.folder || t('br.folder_none')}>
            <Button variant="key" onClick={() => void pick()}>
              {t('look.pick')}
            </Button>
          </SetRow>
          <SetRow label={t('br.name')} hint={t('br.name_hint')}>
            <input
              className="input"
              value={bridge.name}
              placeholder={t('br.name_auto')}
              aria-label={t('br.name')}
              onChange={(e) => set({ name: e.target.value })}
            />
          </SetRow>
        </>
      ) : null}
    </SetSection>
  );
}
