// `() => ++c` and `x => (total = x)` give the value, as in JS; where nothing is
// wanted, only the assignment is done.

function counter(start: number): () => number {
  let c = start;
  return () => ++c;
}

function postCounter(start: number): () => number {
  let c = start;
  return () => c++;
}

export function counters(n: number): number {
  const a = counter(n);
  const b = postCounter(n);
  a();
  b();
  return a() * 1000 + b() * 10 + a() - b();
}

export function setters(n: number): number {
  let total = 0;
  [1, 2, n].forEach((x) => (total += x));
  const set = (v: number) => (total = v);
  const got = set(n * 2);
  const add = (v: number) => (total += v);
  return got * 100 + add(3) + total;
}
