// One Claude limit as a ring: the used share drawn round the circle (green, amber past 60%, red
// past 85%), the percent in the middle and under it the window's name and when it renews.
const RADIUS = 26;
const STROKE = 6;
const SIZE = (RADIUS + STROKE) * 2;
const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
const WARN_FROM = 60;
const ALERT_FROM = 85;

interface Props {
  percent: number;
  label: string;
  // "until 16:00" (may be empty)
  until: string;
}

function toneOf(percent: number): string {
  if (percent >= ALERT_FROM) return 'alert';
  return percent >= WARN_FROM ? 'warn' : 'ok';
}

export function UsageRing({ percent, label, until }: Props) {
  const used = Math.max(0, Math.min(100, percent));
  const offset = CIRCUMFERENCE * (1 - used / 100);
  return (
    <div className={`usage-ring ${toneOf(used)}`} title={until ? `${label} · ${until}` : label}>
      <svg viewBox={`0 0 ${SIZE} ${SIZE}`} aria-hidden="true">
        <circle className="usage-ring-track" cx={SIZE / 2} cy={SIZE / 2} r={RADIUS} strokeWidth={STROKE} />
        <circle
          className="usage-ring-fill"
          cx={SIZE / 2}
          cy={SIZE / 2}
          r={RADIUS}
          strokeWidth={STROKE}
          strokeDasharray={CIRCUMFERENCE}
          strokeDashoffset={offset}
        />
      </svg>
      <b className="usage-ring-value">{Math.round(used)}%</b>
      <span className="usage-ring-label">{label}</span>
      {until ? <span className="usage-ring-until">{until}</span> : null}
    </div>
  );
}
