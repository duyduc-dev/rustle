// Inside `for (const k in r)`, `r[k]` is there: it is a value, not `V | undefined`.

export function total(a: number, b: number): number {
  const r: Record<string, number> = { x: a, y: b, z: 1 };
  let sum = 0;
  for (const k in r) sum += r[k];
  return sum;
}

export function labelled(n: number): string {
  const stock: Record<string, number> = { pears: n, apples: 2 };
  const out: string[] = [];
  for (const name in stock) {
    const count: number = stock[name];
    out.push(`${name}=${count * 2}`);
  }
  return out.join(",");
}

export function texts(): string {
  const names: Record<string, string> = { a: "x", b: "y" };
  let out = "";
  for (const k in names) out += k + names[k].toUpperCase();
  return out;
}

export function lists(): number {
  const groups: Record<string, number[]> = { a: [1, 2], b: [3] };
  let n = 0;
  for (const k in groups) n += groups[k].length * 10 + groups[k][0];
  return n;
}

export function untouched(n: number): number {
  const r: Record<string, number> = { a: 1 };
  let sum = 0;
  for (const k in r) {
    const other = r["missing"] ?? n;
    sum += r[k] + other;
  }
  return sum;
}

export function deleted(): number {
  const r: Record<string, number> = { a: 1, b: 2, c: 3 };
  let sum = 0;
  for (const k in r) {
    delete r["b"];
    sum += r[k];
  }
  return sum;
}
