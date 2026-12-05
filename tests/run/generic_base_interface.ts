// An interface that extends a generic interface: `interface C extends B<number>`.

interface Box<T> {
  value: T;
  label: string;
}

interface Named<T> extends Box<T> {
  id: number;
}

interface Counted extends Box<number> {
  count: number;
}


function total(c: Counted): number {
  return c.value * c.count;
}

function describe<T>(n: Named<T>): string {
  return `${n.id}:${n.label}`;
}

export function counted(v: number, k: number): number {
  const c: Counted = { value: v, label: "x", count: k };
  c.count += 1;
  return total(c);
}

export function named(id: number): string {
  const a: Named<string> = { value: "s", label: "L", id };
  const b: Named<number> = { value: 7, label: "M", id: id + 1 };
  return describe(a) + "|" + describe(b) + "|" + (b.value + 1);
}
