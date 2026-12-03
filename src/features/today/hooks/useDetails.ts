// Opens the details window of a calendar event, a timeline point, work news or a Jira issue (the
// shared question window): an event with "Join" when it has a call link, news and issues with
// "Ask Achaja", which puts the question into the conversation; an issue also with "Open in Jira"
// and, when someone mentioned me there, what they wrote (folded).
import { callLink, eventLines, issueLines, newsLines } from '../../../core/today/details.ts';
import type { TimelineItem } from '../../../core/today/timeline.ts';
import { commands, type CalendarEvent, type JiraIssue, type NewsRecent } from '../../../platform/index.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { DISMISSED, ModalService, type ModalButton } from '../../../shared/ui/modal/ModalService.ts';

const DAY_MS = 24 * 60 * 60_000;
const SECOND_MS = 1000;

// What the timeline's points other than events point back to.
export interface TimelineSources {
  events: CalendarEvent[];
  plan: { time: string; label: string }[];
  due: { key: string; title: string }[];
}

export function useDetails() {
  const t = useT();
  const { lang } = useTranslator();
  const modal = useService(ModalService);
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';

  const clock = {
    time: (date: Date) => date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' }),
    day: (date: Date) => {
      const now = new Date();
      if (date.toDateString() === now.toDateString()) return t('today.today');
      if (date.toDateString() === new Date(now.getTime() + DAY_MS).toDateString()) return t('today.tomorrow');
      return date.toLocaleDateString(locale, { weekday: 'long', day: 'numeric', month: 'long' });
    },
  };

  const showEvent = async (event: CalendarEvent) => {
    const words = { where: t('det.where'), who: t('det.who'), about: t('det.about') };
    const text = eventLines(event, clock, words).join('\n');
    const link = callLink(event.link);
    if (!link) return void (await modal.alert(text, t('btn.close')));
    if (await modal.confirm(text, t('det.join'), t('btn.close'))) void commands.openUrl(link);
  };

  const pointText = (item: TimelineItem, sources: TimelineSources): string => {
    switch (item.kind) {
      case 'plan':
        return `${sources.plan[item.ref]?.label ?? item.title}\n${item.time}\n${t('det.plan')}`;
      case 'due':
        return `${item.title}\n${t('today.due_today')}\n${t('det.jira')}`;
      case 'morning':
        return `${item.title}, ${item.time}\n${t('det.morning')}`;
      case 'limit':
        return `${item.title}, ${item.time}\n${t('det.limit')}`;
      case 'quiet':
        return `${item.title}, ${item.time}\n${t('det.quiet')}`;
      default:
        return item.title;
    }
  };

  const showPoint = (item: TimelineItem, sources: TimelineSources) => {
    if (item.now) return;
    const event = item.kind === 'event' ? sources.events[item.ref] : undefined;
    if (event) return void showEvent(event);
    void modal.alert(pointText(item, sources), t('btn.close'));
  };

  // the window's text (and a folded longer one); on "Ask Achaja" the question goes to the session as if typed
  const showAsking = async (text: string, question: string, more = '') => {
    if (await modal.confirm(text, t('det.ask'), t('btn.close'), more)) void commands.request(`type:${question}`);
  };

  const showNews = (news: NewsRecent) => {
    const lines = newsLines(news, new Date(news.at * SECOND_MS), clock);
    const what = [lines[0], ...lines.slice(2)].join(' — ');
    // older news have an empty original: then the summary is all there is, without the fold
    void showAsking(lines.join('\n'), t('det.ask_news', { news: what }), news.original);
  };

  const showIssue = async (issue: JiraIssue) => {
    const lines = issueLines(issue, { due: t('det.due'), mentioned: t('det.mentioned') });
    const buttons: ModalButton[] = [
      { label: t('btn.close'), value: DISMISSED },
      { label: t('det.ask'), value: 'ask', accent: !issue.url },
    ];
    if (issue.url) buttons.push({ label: t('det.open_jira'), value: 'open', accent: true });
    const choice = await modal.choose(lines.join('\n'), buttons, issue.mention_text);
    if (choice === 'open') void commands.openUrl(issue.url);
    if (choice === 'ask') void commands.request(`type:${t('det.ask_issue', { key: issue.key })}`);
  };

  return { showEvent, showPoint, showNews, showIssue };
}
