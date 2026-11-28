// Demo conversation, log and console screen; `?demo=busy` shows Achaja thinking, `?demo=rec`
// dictating, `?demo=quiet` busy on a call.
const ago = (min: number) => Date.now() / 1000 - min * 60;

const lines = () => [
  { role: 'user', text: 'Co nowego w pracy?', at: ago(42) },
  { role: 'assistant', text: 'Masz 2 nowe sprawy w Jirze i 3 wiadomości na Slacku.\n\n- **PAY-1423** - Tomek pisze, że zwroty częściowe dalej zwracają 502 na stagingu.\n- **WEB-882** - przypisano Ci walidację kodów pocztowych, termin dziś.\n- Kasia pyta na DM, czy przesunąć demo dla klienta na czwartek.\n\n[GŁOS] Dwie sprawy w Jirze, obie na dziś, i Kasia pyta o przesunięcie demo na czwartek.', at: ago(41) },
  { role: 'user', text: 'Odpisz Kasi, że czwartek o 14 mi pasuje', at: ago(39) },
  { role: 'assistant', text: 'Szkic odpowiedzi do Kasi Nowak:\n\n> Jasne, czwartek o 14:00 mi pasuje. Wyślę zaproszenie.\n\nWysłać?\n\n[GŁOS] Mam szkic: czwartek o czternastej mi pasuje, wyślę zaproszenie. Wysłać?', at: ago(39) },
  { role: 'user', text: 'tak', at: ago(38) },
  { role: 'assistant', text: 'Wysłane do Kasi na Slacku.\n\n[GŁOS] Wysłane.', at: ago(38) },
  { role: 'note', text: '⚙ Wybór obiadu ze Slacka: wybrano pierogi ruskie (reakcja 🥟 pod menu na #obiady)', at: ago(30) },
  { role: 'user', text: 'Jak w Confluence jest opisany proces zwrotów częściowych?', at: ago(20) },
  { role: 'assistant', text: 'Według strony „Płatności - zwroty” (przestrzeń PAY, aktualizacja 12.11):\n\n1. Zwrot częściowy tworzy osobną transakcję z odwołaniem do oryginału.\n2. Bramka wymaga kwoty w groszach i identyfikatora idempotencji.\n3. Powyżej 5 000 zł zwrot czeka na akceptację księgowości.\n\nZapisałam to w bazie wiedzy, następnym razem odpowiem od razu.\n\n[GŁOS] Zwrot częściowy to osobna transakcja z odwołaniem do oryginału, kwota w groszach, a powyżej pięciu tysięcy czeka na księgowość.', at: ago(19) },
  { role: 'note', text: '🔔 Za 15 minut: 1:1 z Kasią (Google Meet)', at: ago(8) },
  { role: 'user', text: 'Uruchom agenta, który przygotuje migrację tabeli partnerów', at: ago(13) },
  { role: 'assistant', text: 'Uruchomiłam agenta **migracja-bazy** w projekcie payments-api. Dam znać, gdy skończy.\n\n[GŁOS] Agent migracji ruszył, dam znać po wszystkim.', at: ago(12) },
];

const feed = () => [
  'Stan: czekam na „Achaja”',
  'Mikrofon: Słuchawki (JBL TUNE510BT)',
  'Nowości: Jira 2, Slack 3 (co 5 min)',
  'Plan: Wybór obiadu ze Slacka - zakończone',
  'Agent migracja-bazy: start',
  'Zajęty: wykryto rozmowę (Teams) - mówię tylko na prośbę',
  'Zajęty: koniec rozmowy',
].map((text, i) => ({ seq: i + 1, kind: 'log' as const, text }));

const screen = (busy: boolean, rec: boolean) => ({
  lines: ['╭─ Claude Code ─────────────────────────╮', '│ cwd: P:\\Achaja\\data                   │', '╰───────────────────────────────────────╯', '', '> Co nowego w pracy?', '', '● Sprawdzam Jirę i Slacka…', '  ⎿ searchJiraIssuesUsingJql (6 wyników)', '  ⎿ slack_search_public_and_private (3 wyniki)'],
  rec, input: rec ? 'sprawdź czy Marta dodała recenzję do PR z migracją' : '',
  activity: busy ? 'Przeszukuję Confluence: „limity partnerów API”' : '', busy, dialog: false,
});

export function demoTick(mode: string, feedAfter: number) {
  const busy = mode === 'busy';
  const rec = mode === 'rec';
  return {
    state: rec ? 'recording' : 'idle', paused: false, heard: '', problem: null, screen: screen(busy, rec),
    work: busy ? 'busy' : 'idle', work_since: busy ? Date.now() / 1000 - 47 : 0, work_kind: '', speaking: false,
    feed: feedAfter ? [] : feed(), chat: [], chat_offset: lines().length,
    update: { phase: '', version: '', pct: 0, error: '', manual: false }, tray: true,
    busy: [mode === 'quiet', mode === 'quiet'],
  };
}

export function demoChat(): Record<string, (a: Record<string, unknown>) => unknown> {
  return { chat_history: () => [lines(), lines().length] };
}
