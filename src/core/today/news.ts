// Work news in the Today column: the newest few, listed in the order of the day as the timeline
// is (earlier above, later below).

export interface Dated {
  at: number;
}

export function newsInOrder<T extends Dated>(recent: T[], shown: number): T[] {
  const newest = [...recent].sort((a, b) => b.at - a.at).slice(0, shown);
  return newest.sort((a, b) => a.at - b.at);
}
