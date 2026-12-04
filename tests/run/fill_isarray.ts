// `a.fill(value, start, end)` on any array, and `Array.isArray`.

interface Entry {
  v: number;
}

export function filled(n: number, from: number, to: number): string {
  const a = [1, 2, 3, 4, 5];
  const b = a.fill(n, from, to);
  return a.join(",") + "|" + b.join("") + "|" + b.length;
}

export function fromOnly(n: number, from: number): string {
  const a = ["a", "b", "c", "d"];
  a.fill("z" + n, from);
  return a.join("");
}

export function whole(n: number): string {
  const a: boolean[] = [true, false, true];
  a.fill(n > 0);
  return a.join(",");
}

export function shared(n: number): number {
  // As in JS, every slot holds the same object.
  const cells: Entry[] = [{ v: 1 }, { v: 2 }, { v: 3 }];
  cells.fill({ v: n }, 1);
  cells[1].v += 10;
  return cells[0].v * 1000 + cells[1].v * 100 + cells[2].v;
}

export function arrays(n: number): string {
  const xs = [1, n];
  const pair: [number, string] = [n, "a"];
  return `${Array.isArray(xs)} ${Array.isArray(pair)} ${Array.isArray(n)} ${Array.isArray("s")}`;
}
