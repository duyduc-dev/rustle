// `Array.from({ length: n }, callback)`: the callback may take no parameter at all.

export function zeros(n: number): number[] {
  return Array.from({ length: n }, () => 0);
}

export function grid(rows: number, cols: number): number {
  const g = Array.from({ length: rows }, () => new Array(cols).fill(0));
  g[rows - 1][cols - 1] = 5;
  return g.length * 100 + g[0].length * 10 + g[rows - 1][cols - 1];
}

export function lists(n: number): number {
  const lists = Array.from({ length: n }, () => [1, 2]);
  lists[0].push(3);
  return lists[0].length * 10 + lists[1].length;
}

export function squares(n: number): string {
  return Array.from({ length: n }, (_, i) => i * i).join();
}

export function text(n: number): string {
  return Array.from({ length: n }, () => "ab").join("");
}
