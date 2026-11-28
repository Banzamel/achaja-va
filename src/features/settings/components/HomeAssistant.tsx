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
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  const [status, setStatus] = useState('');
  if (!form) return null;
  const h = form.ha;
  const set = (patch: Partial<typeof h>) => svc.update((f) => ({ ...f, ha: { ...f.ha, ...patch } }));
  const test = async () => {
    setStatus(t('set.testing'));
    const [ok, text] = await commands
      .haTest(h.url, h.token)
      .catch((e) => [false, errorMessage(e)] as [boolean, string]);
    setStatus(`${ok ? '✓' : '✗'} ${text}`);
    if (!ok || h.phone.notify_service) return;
    const phones = await commands.haPhones(h.url, h.token).catch(() => []);
    if (phones.length)
      svc.update((f) => ({ ...f, ha: { ...f.ha, phone: { ...f.ha.phone, notify_service: phones[0] } } }));
  };
  return (
    <SetSection
      title="Home Assistant"
      aside={<Toggle label={t('set.ha_on')} checked={h.enabled} onChange={(enabled) => set({ enabled })} />}
    >
      {h.enabled ? (
        <>
          <SetRow label={t('con.ha_url')}>
            <input
              className="input"
              value={h.url}
              placeholder="http://homeassistant.local:8123"
              aria-label={t('con.ha_url')}
              onChange={(e) => set({ url: e.target.value })}
            />
          </SetRow>
          <SetRow label={t('con.ha_token')} hint={h.has_token ? t('con.ha_token_saved') : t('con.ha_token_hint')}>
            <input
              className="input"
              type="password"
              value={h.token}
              placeholder={h.has_token ? '••••••' : ''}
              aria-label={t('con.ha_token')}
              onChange={(e) => set({ token: e.target.value })}
            />
          </SetRow>
          <SetRow
            label={t('con.ha_check')}
            hint={
              status ||
              (h.phone.notify_service
                ? t('con.ha_phone', { name: h.phone.notify_service.replace('mobile_app_', '') })
                : t('con.ha_test_hint'))
            }
          >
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
