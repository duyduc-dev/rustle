// `static { ... }` runs once, with the static fields, in the order written.

class Table {
  static squares: number[] = [];
  static size: number = 5;
  static {
    for (let i = 0; i < Table.size; i++) {
      Table.squares.push(i * i);
    }
  }
  static total: number = 0;
  static {
    let sum = 0;
    for (const s of Table.squares) {
      sum += s;
    }
    Table.total = sum;
    if (sum > 100) {
      Table.total = -1;
    }
  }

  static at(i: number): number {
    return Table.squares[i];
  }
}

class Names {
  static readonly all: Map<string, number> = new Map();
  static {
    Names.all.set("one", 1);
    Names.all.set("two", 2);
  }
}

export function square(i: number): number {
  return Table.at(i);
}

export function total(): number {
  return Table.total;
}

export function lookup(name: string): number {
  return Names.all.get(name) ?? -1;
}
