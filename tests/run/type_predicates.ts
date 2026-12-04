// `x is T`: a function that says what its argument is. A `filter` with one gives
// an array of the narrower type.

interface Item {
  id: number;
}

function present(x: number | null): x is number {
  return x !== null;
}

// An array of `number | null` made from numbers: every third item is empty.
function holes(n: number): (number | null)[] {
  const a: (number | null)[] = [];
  for (let i = 0; i < n; i++) a.push(i % 3 === 0 ? null : i);
  return a;
}

export function dropNulls(n: number): number {
  const kept: number[] = holes(n).filter((x): x is number => x !== null);
  return kept.reduce((t, x) => t + x, 0) * 10 + kept.length;
}

export function named(n: number): string {
  const all = holes(n);
  const kept: number[] = all.filter(present);
  return kept.join(",") + "/" + present(all[0]);
}

export function words(n: number): string {
  const a: (string | null)[] = [];
  for (let i = 0; i < n; i++) a.push(i % 2 === 0 ? null : "w".repeat(i));
  return a.filter((s): s is string => s !== null && s.length > 1).join("+");
}

export function items(n: number): number {
  const a: (Item | null)[] = [];
  for (let i = 0; i < n; i++) a.push(i % 2 === 0 ? null : { id: i * 7 });
  return a.filter((i): i is Item => i !== null && i.id > 7).map((i) => i.id).join("").length;
}
