// One floating card of the Today column, as in the approved design: a small upper-case title, an
// optional pill on the right (a count or a time), then the content. "wide" cards show only on
// wide screens (two columns), so the narrow column never needs scrolling; "span" cards take both
// columns there.
import type { ReactNode } from 'react';

interface Props {
  title: string;
  pill?: string;
  tone?: 'ok' | 'warn' | 'off';
  wide?: boolean;
  tall?: boolean;
  span?: boolean;
  // a small button in the head, before the pill
  action?: ReactNode;
  children: ReactNode;
}

export function TodayCard({ title, pill, tone = 'ok', wide, tall, span, action, children }: Props) {
  return (
    <section className={`today-card glass ${wide ? 'wide-only' : ''} ${tall ? 'tall' : ''} ${span ? 'span' : ''}`}>
      <div className="today-head">
        <span className="today-title">{title}</span>
        {action}
        {pill ? <span className={`today-pill ${tone}`}>{pill}</span> : null}
      </div>
      {children}
    </section>
  );
}
