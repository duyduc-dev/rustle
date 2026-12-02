// `Array.from({ length: n }, (_, i) => item)`.

export function squares(n: i32): string {
  const list: number[] = Array.from({ length: n }, (_, i) => i * i);
  return list.join(",");
}

export function labels(n: i32): string {
  return Array.from({ length: n }, (_x, i) => `item${i}`).join(" ");
}

export function grid(rows: i32, columns: i32): number {
  const cells: number[][] = Array.from({ length: rows }, (_, row) =>
    Array.from({ length: columns }, (_, column) => row * 10 + column),
  );
  let total = 0;
  for (const line of cells) {
    for (const cell of line) {
      total += cell;
    }
  }
  return total;
}

export function sized(n: number): number {
  return Array.from({ length: n }, (_, i) => i).length;
}

export function counted(): number {
  let calls = 0;
  const list = Array.from({ length: 4 }, (_, i) => {
    calls += 1;
    return i + calls;
  });
  return list[3] * 100 + calls;
}
