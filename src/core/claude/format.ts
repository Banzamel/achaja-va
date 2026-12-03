// Claude tab texts: sizes, the names of the plan's usage windows and when they reset.

export function human(bytes: number): string {
  let value = bytes;
  for (const unit of ['B', 'KB', 'MB', 'GB']) {
    if (value < 1024 || unit === 'GB') {
      const digits = unit === 'B' ? 0 : 1;
      return `${value.toFixed(digits)} ${unit}`;
    }
    value /= 1024;
  }
  return `${value.toFixed(1)} GB`;
}

const pad2 = (n: number) => String(n).padStart(2, '0');

// The usage window of a plan billed by money instead of time.
export const MONTHLY_SPEND = 'monthly_spend';

// "$5.04", as claude.ai shows the spend.
export function money(dollars: number): string {
  return `$${dollars.toFixed(2)}`;
}

// "1.01": the day a monthly limit renews.
export function renewDay(iso: string): string {
  const when = new Date(iso);
  return `${when.getDate()}.${pad2(when.getMonth() + 1)}`;
}

export function windowLabel(key: string, lang: string): string {
  const pl = lang === 'pl';
  const names: [string, string][] = [
    ['five_hour', pl ? '5 godzin' : '5 hours'],
    ['seven_day', pl ? '7 dni' : '7 days'],
    [MONTHLY_SPEND, pl ? 'limit miesięczny' : 'monthly limit'],
  ];
  for (const [prefix, name] of names) {
    if (key === prefix) return name;
    if (key.startsWith(`${prefix}_`)) {
      const rest = key.slice(prefix.length + 1).replace(/_/g, ' ');
      return `${name} · ${rest.charAt(0).toUpperCase()}${rest.slice(1)}`;
    }
  }
  return key.replace(/_/g, ' ');
}

const DAYS = {
  pl: ['nd', 'pon', 'wt', 'śr', 'czw', 'pt', 'sob'],
  en: ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'],
};

const DAY_SECONDS = 24 * 3600;
const WEEK_SECONDS = 7 * DAY_SECONDS;

// Within a day: how long until the reset; within a week: the weekday and the hour; later (a
// monthly limit): the date, as a weekday alone would read as this week.
export function resetText(iso: string | null | undefined, lang: string, now: Date): string {
  if (!iso) return '';
  const when = new Date(iso);
  const secondsLeft = Math.floor((when.getTime() - now.getTime()) / 1000);
  if (Number.isNaN(secondsLeft) || secondsLeft <= 0) return '';
  const pl = lang === 'pl';
  if (secondsLeft < DAY_SECONDS) {
    const hours = Math.floor(secondsLeft / 3600);
    const minutes = Math.floor((secondsLeft % 3600) / 60);
    const span = hours ? `${hours} h ${minutes} min` : `${minutes} min`;
    return pl ? `odnowi się za ${span}` : `resets in ${span}`;
  }
  if (secondsLeft >= WEEK_SECONDS) return pl ? `odnowi się ${renewDay(iso)}` : `resets ${renewDay(iso)}`;
  const day = (pl ? DAYS.pl : DAYS.en)[when.getDay()];
  const clock = `${pad2(when.getHours())}:${pad2(when.getMinutes())}`;
  return pl ? `odnowi się w ${day} ${clock}` : `resets ${day} ${clock}`;
}

// Usage bar colour: calm (the accent) below 70 %, orange below 90 %, red above.
const USAGE_ORANGE_FROM = 70;
const USAGE_RED_FROM = 90;

export function usageColor(pct: number): 'green' | 'orange' | 'red' {
  if (pct < USAGE_ORANGE_FROM) return 'green';
  return pct < USAGE_RED_FROM ? 'orange' : 'red';
}

export function shortDate(ts: number): string {
  const date = new Date(ts * 1000);
  return `${pad2(date.getDate())}.${pad2(date.getMonth() + 1)} ${pad2(date.getHours())}:${pad2(date.getMinutes())}`;
}

export function baseName(path: string): string {
  const parts = path.replace(/[\\/]+$/, '').split(/[\\/]/);
  return parts[parts.length - 1] || path;
}
