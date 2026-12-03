// `type Maybe<T> = T | null`: a name for a type with a hole in it.

type Maybe<T> = T | null;
type List<T> = T[];
type Grid<T> = List<List<T>>;
type Fn<A, B> = (x: A) => B;

interface Box<T> {
  value: T;
}
type Boxes<T> = Box<T>[];

function first<T>(items: List<T>): Maybe<T> {
  return items.length > 0 ? items[0] : null;
}

function apply<A, B>(f: Fn<A, B>, x: A): B {
  return f(x);
}

export function firsts(a: number, b: number): string {
  const nums: List<number> = [a, b];
  const none: List<string> = [];
  const x: Maybe<number> = first(nums);
  const y: Maybe<string> = first(none);
  return (x ?? -1) + "/" + (y ?? "none");
}

export function grid(n: number): number {
  const g: Grid<number> = [[n, 1], [2]];
  let total = 0;
  for (const row of g) {
    for (const cell of row) {
      total += cell;
    }
  }
  return total;
}

export function boxes(n: number): number {
  const bs: Boxes<number> = [{ value: n }, { value: n + 1 }];
  return bs[0].value + bs[1].value;
}

export function applied(n: number): string {
  const f: Fn<number, string> = (x: number): string => "v" + x;
  return apply(f, n);
}
