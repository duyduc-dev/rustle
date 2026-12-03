// `new Array(n).fill(value)` and `Array(n).fill(value)`.

export function zeros(n: i32): number[] {
  return new Array(n).fill(0);
}

export function typed(n: i32): string[] {
  return new Array<string>(n).fill("x");
}

export function flags(n: i32): boolean[] {
  return Array(n).fill(false);
}

export function grid(rows: i32, columns: i32): number {
  const cells: number[][] = Array.from({ length: rows }, (_) => new Array(columns).fill(1));
  cells[0][0] = 5;
  let total = 0;
  for (const row of cells) {
    for (const cell of row) {
      total += cell;
    }
  }
  return total;
}

export function counted(n: i32): number {
  const counts: number[] = new Array(n).fill(0);
  for (let i = 0; i < n * 3; i++) {
    counts[i % n] += 1;
  }
  return counts.join(",").length;
}

export function negative(): number {
  const filled: number[] = new Array(3).fill(-1.5);
  return filled[0] + filled[2] + filled.length;
}
