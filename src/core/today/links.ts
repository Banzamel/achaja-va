// Links in a message as written (Slack writes them as <https://…|label> or bare): https only, each
// once, at most a few, with a short label (the host and the start of the path) for the button.
export interface MessageLink {
  url: string;
  label: string;
}

const MAX_LINKS = 5;
const LABEL_CHARS = 40;
const SLACK_LINK = /<(https:\/\/[^|>\s]+)(?:\|([^>]*))?>/g;
const BARE_LINK = /https:\/\/[^\s<>"']+/g;
// punctuation that ends a sentence, not the address
const TRAILING = /[.,;:!?)\]]+$/;

function labelOf(url: URL, written: string): string {
  const text = written.trim() || `${url.hostname.replace(/^www\./, '')}${url.pathname === '/' ? '' : url.pathname}`;
  return text.length > LABEL_CHARS ? `${text.slice(0, LABEL_CHARS - 1)}…` : text;
}

export function linksIn(text: string): MessageLink[] {
  const found: [string, string][] = [];
  for (const match of text.matchAll(SLACK_LINK)) found.push([match[1], match[2] ?? '']);
  const rest = text.replace(SLACK_LINK, ' ');
  for (const match of rest.matchAll(BARE_LINK)) found.push([match[0].replace(TRAILING, ''), '']);
  const links: MessageLink[] = [];
  for (const [raw, written] of found) {
    let url: URL;
    try {
      url = new URL(raw);
    } catch {
      continue;
    }
    if (url.protocol !== 'https:' || links.some((link) => link.url === url.toString())) continue;
    links.push({ url: url.toString(), label: labelOf(url, written) });
  }
  return links.slice(0, MAX_LINKS);
}

// The text with Slack's <url|label> written as the label alone (the link is a button below).
export function readable(text: string): string {
  return text.replace(SLACK_LINK, (_, url: string, label?: string) => label?.trim() || url);
}
