// One Slack message of the Today column: the time, who (and the channel) and the short summary;
// unfolded, the message as written under the summary, its links as buttons, "Open in Slack" when
// the permalink is known and "Ask Achaja".
import { linksIn, readable } from '../../../core/today/links.ts';
import { commands, type NewsRecent } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';

const SECOND_MS = 1000;
const SLACK_PREFIX = /^Slack:\s*/;

interface Props {
  item: NewsRecent;
  open: boolean;
  onToggle: () => void;
  onAsk: () => void;
}

export function SlackMessage({ item, open, onToggle, onAsk }: Props) {
  const t = useT();
  const who = item.title.replace(SLACK_PREFIX, '');
  const original = readable(item.original);
  const links = linksIn(item.original);

  return (
    <li className={`slack-msg ${open ? 'open' : ''}`}>
      <button type="button" className="slack-head" aria-expanded={open} onClick={onToggle}>
        <span className="today-time">{clockTime(new Date(item.at * SECOND_MS))}</span>
        <span className="slack-what">
          <b className="ellipsis">{who}</b>
          <span className="slack-summary">{item.text}</span>
        </span>
        <span className="slack-chevron">{open ? '▾' : '▸'}</span>
      </button>
      {open ? (
        <div className="slack-body">
          <p className="slack-original">{original || t('today.slack_no_text')}</p>
          {links.length ? (
            <div className="slack-links">
              {links.map((link) => (
                <button
                  key={link.url}
                  type="button"
                  className="slack-link"
                  title={link.url}
                  onClick={() => void commands.openUrl(link.url)}
                >
                  ↗ {link.label}
                </button>
              ))}
            </div>
          ) : null}
          <div className="slack-actions">
            {item.url ? (
              <button type="button" className="today-join" onClick={() => void commands.openUrl(item.url)}>
                {t('today.slack_open')}
              </button>
            ) : null}
            <button type="button" className="slack-ask" onClick={onAsk}>
              {t('det.ask')}
            </button>
          </div>
        </div>
      ) : null}
    </li>
  );
}
