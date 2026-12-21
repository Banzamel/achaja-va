// The Mail tab of the Today column: today's important mail (sorted by Gmail's reading or the mail
// watcher), newest on top - who and about what; with none, when the mail was last checked, or
// that mail checks are off.
import { agoText } from '../../../core/today/today.ts';
import type { PhoneOverview } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { TodayCard } from './TodayCard.tsx';

const SHOWN = 5;
const SECOND_MS = 1000;

function emptyText(t: ReturnType<typeof useT>, phone: PhoneOverview | null, lang: string): string {
  if (!phone?.enabled || (!phone.gmail && !phone.imap)) return t('today.mail_off');
  const ago = agoText(phone.last_check, Date.now() / SECOND_MS, lang);
  return ago ? `${t('today.mail_none')} ${t('today.checked', { ago })}.` : t('today.mail_none');
}

export function MailCard({ phone }: { phone: PhoneOverview | null }) {
  const t = useT();
  const { lang } = useTranslator();
  const mail = (phone?.mail_today ?? []).slice(0, SHOWN);
  const count = phone?.mail_today?.length ?? 0;

  return (
    <TodayCard title={t('today.mail')} pill={count ? t('today.important', { count }) : undefined}>
      {mail.length ? (
        <ul className="slack-list">
          {mail.map((item) => (
            <li key={`${item.at}${item.title}`} className="mail-row">
              <span className="today-time">{clockTime(new Date(item.at * SECOND_MS))}</span>
              <span className="slack-what">
                <b className="ellipsis">{item.title}</b>
                <span className="slack-summary">{item.text}</span>
              </span>
            </li>
          ))}
        </ul>
      ) : (
        <span className="today-sub">{emptyText(t, phone, lang)}</span>
      )}
    </TodayCard>
  );
}
