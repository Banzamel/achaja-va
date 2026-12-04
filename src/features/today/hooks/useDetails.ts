// Opens the details window of a calendar event, a timeline point or a Jira issue (the shared
// question window): an event with "Join" when it has a call link and "Open in Calendar" when its
// page is known; an issue with "Ask Achaja", "Open in Jira" and, when someone mentioned me there,
// what they wrote (folded). "Ask Achaja" under a Slack message puts its question into the
// conversation.
import { calendarPage, callLink, callName, eventLines, issueLines, newsLines } from '../../../core/today/details.ts';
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
    const call = callLink(event.link);
    const page = calendarPage(event.url);
    const buttons: ModalButton[] = [{ label: t('btn.close'), value: DISMISSED }];
    if (page) buttons.push({ label: t('det.open_calendar'), value: 'page', accent: !call });
    if (call) buttons.push({ label: t('det.join_on', { service: callName(call) }), value: 'call', accent: true });
    const choice = await modal.choose(text, buttons);
    if (choice === 'call' && call) void commands.openUrl(call);
    if (choice === 'page' && page) void commands.openUrl(page);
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

  const newsQuestion = (news: NewsRecent): string => {
    const lines = newsLines(news, new Date(news.at * SECOND_MS), clock);
    return t('det.ask_news', { news: [lines[0], ...lines.slice(2)].join(' — ') });
  };

  // "Ask Achaja" under a Slack message: the question goes to the session as if typed
  const askNews = (news: NewsRecent) => void commands.request(`type:${newsQuestion(news)}`);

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

  return { showEvent, showPoint, askNews, showIssue };
}
