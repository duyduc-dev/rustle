// A function with no `return value` is `void`, so its type may be left out, as in TS.
let count = 0;

function hello() {
  count += 1;
  console.log("hi");
}

function early(n: number) {
  if (n > 2) {
    return;
  }
  count += n;
}

class Counter {
  total = 0;
  add(n: number) {
    this.total += n;
  }
}

hello();
early(1);
early(5);

export function run(n: number): number {
  const c = new Counter();
  c.add(n);
  hello();
  early(n);
  return count + c.total;
}
