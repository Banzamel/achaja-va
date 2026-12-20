// Notifications - everything Achaja tells by itself, in one place: work news (Jira, Slack) with
// ONE quiet-hours range for all of them under it, mail reports and the phone. Options that need a
// connector or Home Assistant are greyed out until it is there.
import { quietHours, setQuietHours } from '../../../core/settings/quiet.ts';
import { ANNOUNCE } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Check } from '../../../shared/ui/Check.tsx';
import { GmailSection } from '../components/GmailSection.tsx';
import { PhoneSection } from '../components/PhoneSection.tsx';
import { SetRow } from '../components/SetRow.tsx';
import { SetSection } from '../components/SetSection.tsx';
import { WorkNewsSection } from '../components/WorkNewsSection.tsx';
import { useIntegrations } from '../hooks/useIntegrations.ts';
import { SettingsService } from '../SettingsService.ts';

export function NotificationsPage() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  const { data } = useIntegrations();
  if (!form) return null;
  const mail = form.mail;
  const setMail = (patch: Partial<typeof mail>) =>
    service.update((settings) => ({ ...settings, mail: { ...settings.mail, ...patch } }));
  const setAnnounced = (kind: string, on: boolean) =>
    setMail({ announce: on ? [...mail.announce, kind] : mail.announce.filter((x) => x !== kind) });
  return (
    <div className="set-columns">
      <div className="set-column">
        <WorkNewsSection data={data} />
        <SetSection title={t('not.quiet')}>
          <SetRow label={t('not.quiet_hours')} hint={t('not.quiet_hint')}>
            <input
              className="input"
              value={quietHours(form)}
              placeholder="22:00-07:00"
              aria-label={t('not.quiet_hours')}
              onChange={(e) => service.update((settings) => setQuietHours(settings, e.target.value))}
            />
          </SetRow>
        </SetSection>
        <GmailSection data={data} />
      </div>
      <div className="set-column">
        <SetSection title={t('not.mail')}>
          <SetRow label={t('not.mail_say')} hint={t('not.mail_say_hint')}>
            <div className="set-inline wrap">
              {ANNOUNCE.map((kind) => (
                <Check
                  key={kind}
                  label={t(`set.c_${kind}`)}
                  checked={mail.announce.includes(kind)}
                  onChange={(on) => setAnnounced(kind, on)}
                />
              ))}
            </div>
          </SetRow>
          <SetRow label={t('not.digest')} hint={t('not.digest_hint')}>
            <input
              className="input"
              value={mail.digest_at}
              placeholder="08:00, 16:00"
              aria-label={t('not.digest')}
              onChange={(e) => setMail({ digest_at: e.target.value })}
            />
          </SetRow>
        </SetSection>
        <PhoneSection data={data} />
      </div>
    </div>
  );
}
