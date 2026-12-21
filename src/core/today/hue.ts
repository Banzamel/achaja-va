// A steady colour for a name (a person, a Jira project): the same name always gets the same hue,
// so a list is read by colour before it is read by text.
const HUE_STEPS = 360;
const MULTIPLIER = 31;

export function hueOf(name: string): number {
  let hash = 0;
  for (const char of name) hash = (hash * MULTIPLIER + char.charCodeAt(0)) % HUE_STEPS;
  return hash;
}

// "Jakub Chudarek #it-api" -> "JC"; one word -> its first two letters.
export function initials(name: string): string {
  const words = name
    .replace(/#\S+/g, '')
    .split(/\s+/)
    .filter((word) => /\p{L}/u.test(word));
  if (!words.length) return '?';
  if (words.length === 1) return words[0].slice(0, 2).toUpperCase();
  return (words[0][0] + words[1][0]).toUpperCase();
}
