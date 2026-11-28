// Notifications - everything Achaja tells by itself, in one place: work news (Jira, Slack) with
// ONE quiet-hours range for all of them under it, mail reports and the phone. Options that need a
// connector or Home Assistant are greyed out until it is there.
import { quietHours, setQuietHours } from '../../../core/settings/quiet.ts';
import { ANNOUNCE } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Check } from '../../../shared/ui/Check.tsx';
import { PhoneSection } from '../components/PhoneSection.tsx';
import { SetRow } from '../components/SetRow.tsx';
import { SetSection } from '../components/SetSection.tsx';
import { WorkNewsSection } from '../components/WorkNewsSection.tsx';
import { useIntegrations } from '../hooks/useIntegrations.ts';
import { SettingsService } from '../SettingsService.ts';

export function NotificationsPage() {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  const { data } = useIntegrations();
  if (!form) return null;
  const m = form.mail;
  const setMail = (patch: Partial<typeof m>) => svc.update((f) => ({ ...f, mail: { ...f.mail, ...patch } }));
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
              onChange={(e) => svc.update((f) => setQuietHours(f, e.target.value))}
            />
          </SetRow>
        </SetSection>
      </div>
      <div className="set-column">
        <SetSection title={t('not.mail')}>
          <SetRow label={t('not.mail_say')} hint={t('not.mail_say_hint')}>
            <div className="set-inline wrap">
              {ANNOUNCE.map((c) => (
                <Check
                  key={c}
                  label={t(`set.c_${c}`)}
                  checked={m.announce.includes(c)}
                  onChange={(on) => setMail({ announce: on ? [...m.announce, c] : m.announce.filter((x) => x !== c) })}
                />
              ))}
            </div>
          </SetRow>
          <SetRow label={t('not.digest')} hint={t('not.digest_hint')}>
            <input
              className="input"
              value={m.digest_at}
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
