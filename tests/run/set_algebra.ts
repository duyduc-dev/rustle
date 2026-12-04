// `Set` union, intersection, difference and the yes/no questions about two sets.

function show(s: Set<number>): string {
  const out: number[] = [];
  for (const x of s) out.push(x);
  return out.join(",");
}

export function combine(n: number): string {
  const a = new Set<number>([1, 2, 3, n]);
  const b = new Set<number>([3, 4, 2, 9]);
  return [
    show(a.union(b)),
    show(a.intersection(b)),
    show(a.difference(b)),
    show(a.symmetricDifference(b)),
    show(b.union(a)),
    show(b.intersection(a)),
  ].join("|");
}

export function questions(n: number): string {
  const a = new Set<number>([1, 2]);
  const b = new Set<number>([1, 2, 3]);
  const c = new Set<number>([n]);
  return `${a.isSubsetOf(b)}${b.isSubsetOf(a)}${b.isSupersetOf(a)}${a.isSupersetOf(b)}${a.isDisjointFrom(c)}${c.isDisjointFrom(a)}`;
}

export function words(): string {
  const a = new Set<string>(["x", "y"]);
  const b = new Set<string>(["y", "z"]);
  const u = a.union(b);
  u.add("w");
  return `${u.size} ${a.size} ${[...a.difference(b)].join("")}`;
}

export function order(): string {
  const big = new Set<number>([5, 4, 3, 2, 1]);
  const small = new Set<number>([2, 5]);
  return `${show(big.intersection(small))}|${show(small.intersection(big))}|${show(big.difference(small))}|${show(big.symmetricDifference(small))}`;
}
