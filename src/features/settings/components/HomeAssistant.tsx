// Home Assistant: on/off, the address and the long-lived token (never shown; empty keeps it), and
// Test - which also finds the phones with the HA app and picks the first one for the alerts.
import { useState } from 'react';
import { commands, errorMessage } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function HomeAssistant() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  const [status, setStatus] = useState('');
  if (!form) return null;
  const ha = form.ha;
  const set = (patch: Partial<typeof ha>) =>
    service.update((settings) => ({ ...settings, ha: { ...settings.ha, ...patch } }));
  const test = async () => {
    setStatus(t('set.testing'));
    const [ok, text] = await commands
      .haTest(ha.url, ha.token)
      .catch((e) => [false, errorMessage(e)] as [boolean, string]);
    setStatus(`${ok ? '✓' : '✗'} ${text}`);
    if (!ok || ha.phone.notify_service) return;
    const phones = await commands.haPhones(ha.url, ha.token).catch(() => []);
    if (!phones.length) return;
    service.update((settings) => {
      const phone = { ...settings.ha.phone, notify_service: phones[0] };
      return { ...settings, ha: { ...settings.ha, phone } };
    });
  };
  // The HA app registers phones as "mobile_app_<device>"; the device part is the name people know.
  const phoneName = ha.phone.notify_service.replace('mobile_app_', '');
  const checkHint = ha.phone.notify_service ? t('con.ha_phone', { name: phoneName }) : t('con.ha_test_hint');
  return (
    <SetSection
      title="Home Assistant"
      aside={<Toggle label={t('set.ha_on')} checked={ha.enabled} onChange={(enabled) => set({ enabled })} />}
    >
      {ha.enabled ? (
        <>
          <SetRow label={t('con.ha_url')}>
            <input
              className="input"
              value={ha.url}
              placeholder="http://homeassistant.local:8123"
              aria-label={t('con.ha_url')}
              onChange={(e) => set({ url: e.target.value })}
            />
          </SetRow>
          <SetRow label={t('con.ha_token')} hint={ha.has_token ? t('con.ha_token_saved') : t('con.ha_token_hint')}>
            <input
              className="input"
              type="password"
              value={ha.token}
              placeholder={ha.has_token ? '••••••' : ''}
              aria-label={t('con.ha_token')}
              onChange={(e) => set({ token: e.target.value })}
            />
          </SetRow>
          <SetRow label={t('con.ha_check')} hint={status || checkHint}>
            <Button variant="key" onClick={() => void test()}>
              {t('set.test')}
            </Button>
          </SetRow>
        </>
      ) : (
        <div className="set-empty">{t('con.ha_off')}</div>
      )}
    </SetSection>
  );
}
