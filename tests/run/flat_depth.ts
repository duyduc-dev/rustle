// `flat(depth)`: how many levels of nested arrays are opened.
function describe(items: number[]): string {
  return items.join(",");
}

export function levels(n: number): string {
  const deep: number[][][] = [[[n], [n + 1]], [[n + 2, n + 3]], []];
  const one: number[][] = deep.flat();
  const two: number[] = deep.flat(2);
  const all = deep.flat(Infinity) as number[];
  const same: number[][][] = deep.flat(0);
  return `${one.length} ${describe(two)} ${describe(all)} ${same.length}`;
}

export function deeper(n: number): string {
  const grid: string[][][][] = [[[["a"], ["b"]], [["c"]]], [[["d", "e"]]]];
  const three: string[] = grid.flat(3);
  const some: string[][][] = grid.flat(1);
  // More than there is to open stops at the items.
  const lots: string[] = grid.flat(9);
  return `${three.join("")} ${some.length} ${lots.length + n}`;
}

export function copies(n: number): number {
  const rows: number[][] = [[n], [n, n]];
  const flat: number[] = rows.flat(1);
  flat.push(0);
  return rows[0].length + flat.length;
}
