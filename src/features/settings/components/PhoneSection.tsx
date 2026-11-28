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

export function PhoneSection({ data }: { data: Integrations | null }) {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  if (!form) return null;
  const p = form.ha.phone;
  const set = (patch: Partial<Phone>) =>
    svc.update((f) => ({ ...f, ha: { ...f.ha, phone: { ...f.ha.phone, ...patch } } }));
  const calendar = connected(data, 'calendar');
  const ready = form.ha.enabled && !!p.notify_service;
  return (
    <SetSection
      title={t('not.phone')}
      aside={
        <Toggle
          label={t('set.ph_on')}
          checked={p.enabled && ready}
          disabled={!ready}
          onChange={(enabled) => set({ enabled })}
        />
      }
    >
      {!ready ? <div className="set-empty">{t('not.phone_need')}</div> : null}
      {ready && p.enabled ? (
        <>
          <SetRow label={t('set.ph_mode')}>
            <select
              className="input select"
              value={phoneMode(p)}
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
              checked={p.silent_override}
              onChange={(silent_override) => set({ silent_override })}
            />
          </SetRow>
          <SetRow label={t('not.phone_mail')}>
            <div className="set-inline wrap">
              <Check label="Gmail" checked={p.gmail} onChange={(gmail) => set({ gmail })} />
              <Check label={t('not.phone_boxes')} checked={p.imap} onChange={(imap) => set({ imap })} />
            </div>
          </SetRow>
          <SetRow
            label={t('set.ph_calendar')}
            hint={calendar ? t('not.calendar_hint', { min: p.calendar_minutes || 15 }) : t('not.calendar_need')}
            disabled={!calendar}
          >
            <div className="set-inline">
              <input
                className="input time"
                value={String(p.calendar_minutes || 15)}
                disabled={!calendar}
                aria-label={t('set.ph_cal_minutes')}
                onChange={(e) => set({ calendar_minutes: Number(e.target.value.replace(/\D/g, '')) || 15 })}
              />
              <Toggle
                label={t('set.ph_calendar')}
                checked={p.calendar && calendar}
                disabled={!calendar}
                onChange={(v) => set({ calendar: v })}
              />
            </div>
          </SetRow>
        </>
      ) : null}
    </SetSection>
  );
}
