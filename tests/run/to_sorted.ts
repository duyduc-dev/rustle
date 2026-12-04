// `toSorted` and `toReversed` give a changed copy and leave the array alone.

export function sorted(a: number[]): string {
  const b = a.toSorted((x, y) => x - y);
  return `${a.join(",")}|${b.join(",")}`;
}

export function words(a: string[]): string {
  const b = a.toSorted();
  const c = a.toSorted((x, y) => y.length - x.length);
  return `${a.join(",")}|${b.join(",")}|${c.join(",")}`;
}

export function reversed(a: number[]): string {
  const b = a.toReversed();
  b.push(0);
  return `${a.join(",")}|${b.join(",")}`;
}

export function chained(a: number[]): number {
  return a.toSorted((x, y) => y - x).toReversed().at(0) ?? -1;
}
