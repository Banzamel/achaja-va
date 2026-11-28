// Work news in the Today panel: Jira and Slack (green while their connector is connected), the
// morning review's hour, and the newest items; the full text of each is a note in the chat.
import { agoText } from '../../../core/today/today.ts';
import type { NewsOverview } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';

export function NewsCard({ news }: { news: NewsOverview | null }) {
  const t = useT();
  const { lang } = useTranslator();
  if (!news) return null;
  const chip = (on: boolean, label: string) => <span key={label} className={`today-chip ${on ? 'on' : ''}`}>{on ? '●' : '○'} {label}</span>;
  const chips = [
    news.jira ? chip(news.jira_status === 'connected', 'Jira') : null,
    news.slack ? chip(news.slack_status === 'connected', 'Slack') : null,
    news.morning ? <span key="morning" className="today-chip on">☀ {news.morning_at}</span> : null,
  ].filter(Boolean);
  const ago = agoText(news.last_check, Date.now() / 1000, lang);
  return (
    <section className="today-card glass">
      <span className="today-title">{t('today.news')}</span>
      {news.enabled ? (
        <>
          <div className="today-chips">{chips}</div>
          {news.recent.slice(0, 3).map((r) => (
            <div key={`${r.at}-${r.title}`} className="today-news">
              <b className="ellipsis">{r.title}</b>
              <span className="muted small ellipsis">{r.text}</span>
            </div>
          ))}
          {ago ? <span className="muted small">{t('today.checked', { ago })}</span> : null}
        </>
      ) : (
        <span className="muted small">{t('today.news_off')}</span>
      )}
    </section>
  );
}
