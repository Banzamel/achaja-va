// The Plan tab's rows: an icon per kind and when it runs next (↻ for repeated items).

export interface PlanRow {
  id: number;
  kind: string;
  label: string;
  next: number;
  repeat: boolean;
  report_mtime: number;
  paused_until: number | null;
  last: string;
}

const ICONS: Record<string, string> = { say: '🔔', prompt: '💬', job: '⚙' };

export function planIcon(kind: string): string {
  return ICONS[kind] ?? '•';
}

export function planWhen(row: PlanRow): string {
  const date = new Date(row.next * 1000);
  const pad = (n: number) => String(n).padStart(2, '0');
  return `${pad(date.getDate())}.${pad(date.getMonth() + 1)} ${pad(date.getHours())}:${pad(date.getMinutes())}${row.repeat ? '  ↻' : ''}`;
}

// A list key that changes when the plan changes (rows are redrawn only then).
export function planKey(rows: PlanRow[]): string {
  return rows.map((row) => `${row.id}:${row.next}:${row.report_mtime}`).join('|');
}
