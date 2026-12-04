// An array as text: the items joined with commas, as `join()` does.

export function direct(a: number[]): string {
  return a.toString();
}

export function inTemplate(a: string[]): string {
  return `list: ${a}!`;
}

export function viaString(a: boolean[]): string {
  return String(a);
}

export function plus(a: i32[]): string {
  return "[" + a + "]";
}

export function nullable(n: number): string {
  const a: (number | null)[] = [n, null, n + 1];
  return `${a}`;
}

export function readonlyList(a: readonly number[]): string {
  return a.toString();
}
