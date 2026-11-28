// A read-only text area in a card that keeps following the end while the user is at the end
// (logs, the agent's progress, the console).
import { useEffect, useRef } from 'react';

// Pixels from the bottom that still count as "at the end" (fractional scroll positions).
const END_SLACK = 8;

export function TextPanel({ text, mono, className }: { text: string; mono?: boolean; className?: string }) {
  const ref = useRef<HTMLPreElement>(null);
  const atEnd = useRef(true);
  useEffect(() => {
    const panel = ref.current;
    if (panel && atEnd.current) panel.scrollTop = panel.scrollHeight;
  }, [text]);
  const onScroll = () => {
    const panel = ref.current;
    if (panel) atEnd.current = panel.scrollTop + panel.clientHeight >= panel.scrollHeight - END_SLACK;
  };
  return (
    <pre ref={ref} className={`text-panel ${mono ? 'mono' : ''} ${className ?? ''}`} onScroll={onScroll}>
      {text}
    </pre>
  );
}
