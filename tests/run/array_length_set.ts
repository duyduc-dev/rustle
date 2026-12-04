// `a.length = n` cuts an array short; `a.length = 0` empties it.

export function clear(n: number): string {
  const a: number[] = [1, 2, 3, n];
  a.length = 0;
  a.push(n);
  return `${a.length}:${a.join()}`;
}

export function cut(n: number): string {
  const a: string[] = ["a", "b", "c", "d"];
  a.length = n;
  return a.join("") + a.length;
}

export function same(): number {
  const a: number[] = [1, 2];
  a.length = a.length;
  return a.length;
}

export function shared(n: number): number {
  const a: number[] = [1, 2, 3];
  const b = a;
  b.length = n;
  return a.length;
}
