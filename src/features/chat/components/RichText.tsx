// A message's text with Claude's **bold** and `code` shown as such instead of the raw marks.
import type { ReactNode } from 'react';
import { inlineParts } from '../../../core/assistant/inline.ts';

type InlinePart = ReturnType<typeof inlineParts>[number];

function renderPart(part: InlinePart, key: number): ReactNode {
  if (part.kind === 'bold') return <b key={key}>{part.text}</b>;
  if (part.kind === 'code') return <code key={key}>{part.text}</code>;
  return part.text;
}

export function RichText({ text }: { text: string }) {
  return <>{inlineParts(text).map(renderPart)}</>;
}
