// The comma operator, as a statement and in the update of a `for`.

export function twoCounters(n: number): string {
  let sum = 0;
  let trail = "";
  for (let i = 0, j = n; i < j; i++, j--) {
    sum += i * j;
    trail += i + "-" + j + ";";
  }
  return sum + "|" + trail;
}

export function statement(n: number): number {
  let a = 1;
  let b = 10;
  a += n, b -= n;
  a++, b--, a *= 2;
  return a * 100 + b;
}

export function withCall(n: number): number {
  let total = 0;
  const bump = (by: number): void => {
    total += by;
  };
  let i = 0;
  for (; i < n; bump(i), i++) {}
  return total * 10 + i;
}

export function whileSteps(n: number): number {
  let i = 0;
  let steps = 0;
  while (i < n) {
    i += 2, steps++;
    if (steps > 100) break;
  }
  return i * 1000 + steps;
}
