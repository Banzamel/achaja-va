// A message's text with Claude's **bold** and `code` shown as such instead of the raw marks.
import { inlineParts } from '../../../core/assistant/inline.ts';

export function RichText({ text }: { text: string }) {
  return (
    <>
      {inlineParts(text).map((p, i) =>
        p.kind === 'bold' ? <b key={i}>{p.text}</b> : p.kind === 'code' ? <code key={i}>{p.text}</code> : p.text,
      )}
    </>
  );
}
