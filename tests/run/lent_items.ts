// Reading inside an item of an array, which lends the item. Nothing may change
// the array while it is lent, whatever stands in the brackets.

interface Item {
  id: i32;
  name: string;
  note?: string;
  list: i32[];
}

class Counter {
  private grid: i32[][];
  constructor(grid: i32[][]) {
    this.grid = grid;
  }
  // A getter that changes the very array being read.
  get grow(): i32 {
    this.grid.push([9]);
    this.grid[0].push(8);
    return 0;
  }
  read(): i32 {
    return this.grid[0][this.grow] + this.grid[this.grid.length - 1][this.grow];
  }
}

function push(grid: i32[][]): i32 {
  grid.push([grid.length]);
  grid[0] = [7, 6, 5];
  return 1;
}

function build(n: i32): i32[][] {
  const grid: i32[][] = [];
  for (let y: i32 = 0; y < n; y++) {
    const row: i32[] = [];
    for (let x: i32 = 0; x < n; x++) row.push((x + y) % n);
    grid.push(row);
  }
  return grid;
}

export function nested(n: i32): string {
  const grid = build(n);
  const cube: i32[][][] = [grid, build(n)];
  let sum: i32 = 0;
  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      // The position reads the same arrays.
      sum += grid[y][grid[y][x]] + grid[grid[x][y]][x] + cube[y % 2][x][cube[0][y][x]];
      grid[y][x] += grid[x][y] % 3;
      grid[y][x] %= n;
    }
  }
  return `${sum} ${grid[n - 1][n - 1]} ${grid[0].length} ${cube[1][0].join()}`;
}

export function changing(n: i32): string {
  const grid = build(n);
  // Calls between the brackets: the array is not lent while they run.
  const a = grid[0][push(grid)];
  const b = grid[push(grid)][0];
  const c = grid[grid.length - 1][grid[0].pop() * 0];
  const d = new Counter(grid).read();
  return `${a} ${b} ${c} ${d} ${grid.length}`;
}

export function objects(n: i32): string {
  const items: Item[] = [];
  for (let i: i32 = 0; i < n; i++) items.push({ id: i, name: `n${i}`, list: [i, i * 2] });
  const words = items.map((item) => item.name);
  let total: i32 = 0;
  for (let i = 0; i < items.length; i++) {
    total += items[i].id + items[i].name.length + items[i].list[1] + words[i].length + items[items[i].id].list.length;
    items[i].id += items[i].list[0];
    items[i].name += words[i][0];
  }
  return `${total} ${items[0].name} ${items[n - 1].id} ${items[0].note ?? "-"} ${words[0].charAt(1)}`;
}

export function past(y: i32, x: i32): i32 {
  const grid = build(3);
  return grid[y][x]; // stop: past
}
