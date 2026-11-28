// What the listener hears and does: times faint, errors red.
import { useEffect, useRef } from 'react';
import { logLine } from '../../../core/assistant/terminal.ts';

// How close to the bottom still counts as "at the end", so the view keeps following new lines.
const END_SLACK_PX = 8;

export function LogView({ lines }: { lines: string[] }) {
  const box = useRef<HTMLDivElement>(null);
  const atEnd = useRef(true);

  useEffect(() => {
    const list = box.current;
    if (list && atEnd.current) list.scrollTop = list.scrollHeight;
  }, [lines]);

  const onScroll = () => {
    const list = box.current;
    if (list) atEnd.current = list.scrollTop + list.clientHeight >= list.scrollHeight - END_SLACK_PX;
  };

  return (
    <div className="tab-page">
      <div className="card grow-card log" ref={box} onScroll={onScroll}>
        {lines.map((line, i) => {
          const entry = logLine(line);
          return (
            <div key={i} className={entry.error ? 'log-line err' : 'log-line'}>
              <span className="log-time">{entry.time} </span>
              {entry.text}
            </div>
          );
        })}
      </div>
    </div>
  );
}
