// Notifications · the phone (through Home Assistant): how it is told, a voice louder than silent
// mode, which mail counts and the Google Calendar reminders (greyed out without the connector).
import { connected } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import { phoneMode, setPhoneMode, type PhoneMode } from '../../../core/settings/form.ts';
import type { SettingsForm } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Check } from '../../../shared/ui/Check.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

const MODES: PhoneMode[] = ['both', 'push', 'voice'];
type Phone = SettingsForm['ha']['phone'];
// Minutes before an event when its reminder goes out, unless the user sets another number.
const DEFAULT_REMINDER_MIN = 15;

export function PhoneSection({ data }: { data: Integrations | null }) {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const phone = form.ha.phone;
  const set = (patch: Partial<Phone>) =>
    service.update((settings) => ({ ...settings, ha: { ...settings.ha, phone: { ...settings.ha.phone, ...patch } } }));
  const calendar = connected(data, 'calendar');
  const ready = form.ha.enabled && !!phone.notify_service;
  const minutes = phone.calendar_minutes || DEFAULT_REMINDER_MIN;
  return (
    <SetSection
      title={t('not.phone')}
      aside={
        <Toggle
          label={t('set.ph_on')}
          checked={phone.enabled && ready}
          disabled={!ready}
          onChange={(enabled) => set({ enabled })}
        />
      }
    >
      {!ready ? <div className="set-empty">{t('not.phone_need')}</div> : null}
      {ready && phone.enabled ? (
        <>
          <SetRow label={t('set.ph_mode')}>
            <select
              className="input select"
              value={phoneMode(phone)}
              aria-label={t('set.ph_mode')}
              onChange={(e) => set(setPhoneMode(e.target.value as PhoneMode))}
            >
              {MODES.map((mode) => (
                <option key={mode} value={mode}>
                  {t(`set.ph_${mode}`)}
                </option>
              ))}
            </select>
          </SetRow>
          <SetRow label={t('not.phone_loud')} hint={t('not.phone_loud_hint')}>
            <Toggle
              label={t('not.phone_loud')}
              checked={phone.silent_override}
              onChange={(silent_override) => set({ silent_override })}
            />
          </SetRow>
          <SetRow label={t('not.phone_mail')}>
            <div className="set-inline wrap">
              <Check label="Gmail" checked={phone.gmail} onChange={(gmail) => set({ gmail })} />
              <Check label={t('not.phone_boxes')} checked={phone.imap} onChange={(imap) => set({ imap })} />
            </div>
          </SetRow>
          <SetRow
            label={t('set.ph_calendar')}
            hint={calendar ? t('not.calendar_hint', { min: minutes }) : t('not.calendar_need')}
            disabled={!calendar}
          >
            <div className="set-inline">
              <input
                className="input time"
                value={String(minutes)}
                disabled={!calendar}
                aria-label={t('set.ph_cal_minutes')}
                onChange={(e) =>
                  set({ calendar_minutes: Number(e.target.value.replace(/\D/g, '')) || DEFAULT_REMINDER_MIN })
                }
              />
              <Toggle
                label={t('set.ph_calendar')}
                checked={phone.calendar && calendar}
                disabled={!calendar}
                onChange={(on) => set({ calendar: on })}
              />
            </div>
          </SetRow>
        </>
      ) : null}
    </SetSection>
  );
}
