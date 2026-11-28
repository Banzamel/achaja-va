// The inline Markdown Claude writes in its answers (**bold**, `code`) as parts to render; anything
// else stays text as it was (lists and line breaks are kept by the bubble's pre-wrap).

export interface InlinePart {
  kind: 'text' | 'bold' | 'code';
  text: string;
}

const TOKEN = /\*\*([^*\n]+)\*\*|`([^`\n]+)`/g;

export function inlineParts(text: string): InlinePart[] {
  const parts: InlinePart[] = [];
  let last = 0;
  for (const match of text.matchAll(TOKEN)) {
    const at = match.index ?? 0;
    if (at > last) parts.push({ kind: 'text', text: text.slice(last, at) });
    parts.push(match[1] !== undefined ? { kind: 'bold', text: match[1] } : { kind: 'code', text: match[2] });
    last = at + match[0].length;
  }
  if (last < text.length) parts.push({ kind: 'text', text: text.slice(last) });
  return parts;
}
