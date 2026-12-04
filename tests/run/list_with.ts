// `a.with(i, v)` and `a.toSpliced(...)`: copies, the original is not changed.

export function replace(a: number[], i: number, v: number): string {
  const b = a.with(i, v);
  return `${a.join(",")}|${b.join(",")}`;
}

export function remove(a: number[], at: number, count: number): string {
  const b = a.toSpliced(at, count);
  return `${a.join(",")}|${b.join(",")}`;
}

export function insert(a: string[], at: number): string {
  return a.toSpliced(at, 0, "x", "y").join(",") + "/" + a.length;
}

export function tail(a: number[], at: number): string {
  return a.toSpliced(at).join(",");
}

export function frozen(a: readonly number[]): number {
  return a.with(0, 9)[0] + a.toSpliced(0, 1).length;
}
