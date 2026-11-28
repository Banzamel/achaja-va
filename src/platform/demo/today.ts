// Demo data of the Today column, the top bar's chips, the plan and the agents: a busy work day.
const now = () => Date.now() / 1000;
const at = (h: number, m: number) => {
  const d = new Date();
  d.setHours(h, m, 0, 0);
  return d;
};
const iso = (d: Date) => d.toISOString();
const ago = (min: number) => now() - min * 60;
const todayIso = () => {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
};

const recent = () => [
  { source: 'slack', title: '#zespol-backend', text: 'Marta: czy ktoś może zerknąć na PR z migracją bazy przed 15?', at: ago(4) },
  { source: 'jira', title: 'PAY-1423', text: 'Nowy komentarz od Tomka: „Na stagingu dalej zwraca 502 przy zwrotach częściowych”', at: ago(18) },
  { source: 'slack', title: 'DM · Kasia Nowak', text: 'Hej, przesuniemy demo dla klienta na czwartek? Mają święto w środę.', at: ago(35) },
  { source: 'jira', title: 'WEB-882', text: 'Przypisano Ci: Formularz rejestracji nie waliduje polskich kodów pocztowych', at: ago(52) },
  { source: 'slack', title: '#obiady', text: 'Menu na dziś: pierogi ruskie, żurek, sałatka z kurczakiem, burger wege', at: ago(70) },
];

const issues = () => [
  { key: 'PAY-1423', title: 'Zwroty częściowe zwracają 502 na stagingu', due: todayIso() },
  { key: 'WEB-882', title: 'Walidacja polskich kodów pocztowych w formularzu rejestracji', due: todayIso() },
  { key: 'API-310', title: 'Limit zapytań dla partnerów - dokumentacja i testy obciążeniowe', due: '' },
  { key: 'PAY-1398', title: 'Raport miesięczny prowizji generuje się dwa razy', due: '' },
  { key: 'OPS-77', title: 'Przenieść cron z backupami na nowy serwer', due: '' },
  { key: 'WEB-901', title: 'Dark mode w panelu klienta - poprawki kontrastu', due: '' },
];

// Around the current hour, so there is always something past and something ahead.
const soon = (min: number) => {
  const d = new Date(Date.now() + min * 60000);
  d.setMinutes(Math.round(d.getMinutes() / 15) * 15, 0, 0);
  return d;
};
const events = () => [
  { title: 'Daily zespołu backend', start: iso(soon(-150)), location: 'Google Meet' },
  { title: 'Przegląd sprintu z Product Ownerem', start: iso(soon(-60)), location: 'Sala Wisła, 3 piętro' },
  { title: '1:1 z Kasią', start: iso(soon(20)), location: 'Google Meet' },
  { title: 'Demo dla klienta - moduł płatności', start: iso(soon(90)), location: 'Teams' },
  { title: 'Retro sprintu', start: iso(soon(150)), location: 'Sala Odra' },
];

const plan = () => [
  { id: 1, kind: 'job', label: 'Wybór obiadu ze Slacka (#obiady)', next: at(9, 45).getTime() / 1000 + 86400, repeat: true, report_mtime: ago(200), paused_until: null, last: 'Wybrano: pierogi ruskie (reakcja 🥟)' },
  { id: 2, kind: 'job', label: 'Miejsce w garażu na jutro (dokument „Garaż - grafik”)', next: soon(40).getTime() / 1000, repeat: true, report_mtime: ago(1500), paused_until: null, last: 'Miejsce 14 zarezerwowane' },
  { id: 3, kind: 'say', label: 'Przypomnij o wysłaniu raportu godzin do HR', next: soon(70).getTime() / 1000, repeat: false, report_mtime: 0, paused_until: null, last: '' },
  { id: 4, kind: 'prompt', label: 'Poranny przegląd pracy', next: at(8, 0).getTime() / 1000 + 86400, repeat: true, report_mtime: ago(400), paused_until: null, last: '' },
  { id: 5, kind: 'job', label: 'Cotygodniowe podsumowanie sprintu na #zespol-backend', next: at(16, 0).getTime() / 1000 + 6 * 86400, repeat: true, report_mtime: ago(9000), paused_until: now() + 7 * 86400, last: 'Wysłano po potwierdzeniu' },
  { id: 6, kind: 'job', label: 'Sprawdzaj status wdrożenia PAY-1423 na produkcji co godzinę i daj znać, gdy przejdzie testy', next: soon(35).getTime() / 1000, repeat: true, report_mtime: ago(30), paused_until: 0, last: 'Pipeline #4471 w toku (testy integracyjne)' },
];

const agents = () => [
  { name: 'migracja-bazy', working: true, minutes: 12, finished_at: 0 },
  { name: 'testy-zwrotow', working: true, minutes: 4, finished_at: 0 },
  { name: 'raport-prowizji', working: false, minutes: 23, finished_at: ago(45) },
];

export function demoToday(): Record<string, (a: Record<string, unknown>) => unknown> {
  return {
    news_overview: () => ({
      enabled: true, jira: true, jira_status: 'connected', slack: true, slack_status: 'connected',
      morning: true, morning_at: '08:00', last_check: ago(2), recent: recent(), open_issues: issues(), quiet_from: '20:00',
    }),
    phone_overview: () => {
      const evs = events();
      const next = evs.find((e) => new Date(e.start).getTime() > Date.now()) ?? evs[evs.length - 1];
      return {
        enabled: true, gmail: true, gmail_status: 'connected', accounts: 2, imap: true, calendar: true, calendar_status: 'connected',
        last_check: ago(1), pending: 0, next_event: next, events_today: evs, mail_important: 3,
      };
    },
    phone_connectors: () => ({ gmail: 'connected', calendar: 'connected', atlassian: 'connected', slack: 'connected', drive: 'needs-auth' }),
    plan_items: () => plan(),
    plan_detail: (a) => {
      const r = plan().find((p) => p.id === a.id);
      return r ? [`${r.label}\nZasady: tylko odczyt, reakcja na Slacku po wyborze.\nUprawnienia: slack`, r.last ? `Ostatni raport:\n${r.last}` : null] : null;
    },
    plan_run: () => 'Wybór obiadu|uruchomione',
    agents_list: () => agents(),
    agent_log: (a) => [`[${String(a.name)}] Analizuję schemat bazy…\nZnaleziono 14 tabel do migracji.\nTworzę skrypt migracji 0042_partners.sql\nUruchamiam testy: 128/131 zielone`, 4],
    claude_usage: () => [
      { key: 'five_hour', percent: 64, resets_at: iso(new Date(Date.now() + 97 * 60000)) },
      { key: 'seven_day', percent: 38, resets_at: iso(new Date(Date.now() + 3 * 86400000)) },
      { key: 'seven_day_opus', percent: 12, resets_at: iso(new Date(Date.now() + 3 * 86400000)) },
    ],
  };
}
