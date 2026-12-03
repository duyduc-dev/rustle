// `i++`, `--i` and `x = y` used as values, as in JS.

class Counter {
  next: i32 = 1;
  hits: number = 0;
  take(): i32 {
    return this.next++;
  }
  bump(): number {
    return ++this.hits;
  }
}

let global: number = 10;

function useGlobal(): number {
  return global++ + global;
}

export function post(): number {
  let i = 5;
  const a = i++;
  const b = i;
  return a * 100 + b * 10 + i;
}

export function pre(): number {
  let i = 5;
  const a = ++i;
  const b = --i;
  return a * 100 + b * 10 + i;
}

export function sumWith(values: number[]): number {
  let i = 0;
  let total = 0;
  while (i < values.length) {
    total += values[i++];
  }
  return total + i;
}

export function ids(n: i32): i32 {
  const c = new Counter();
  let last: i32 = 0;
  for (let k: i32 = 0; k < n; k += 1) {
    last = c.take();
  }
  return last * 1000 + c.next;
}

export function prefixField(n: i32): number {
  const c = new Counter();
  let out = 0;
  for (let k: i32 = 0; k < n; k += 1) {
    out = out * 10 + c.bump();
  }
  return out;
}

export function globals(): number {
  return useGlobal() * 1000 + global;
}

export function orderOfEvaluation(): string {
  let i = 0;
  const parts = [i++, i++, ++i, i--];
  return parts.join(",") + "|" + i;
}

export function inCondition(): number {
  let i = 0;
  let steps = 0;
  while (i++ < 4) {
    steps += i;
  }
  return steps * 10 + i;
}

export function chained(): number {
  let a = 0;
  let b = 0;
  a = b = 7;
  return a * 10 + b;
}

export function assignedValue(): number {
  let x = 1;
  let y = (x += 4) * 2;
  y += (x = 3);
  return x * 100 + y;
}

export function withCounterVariable(n: i32): number {
  let total = 0;
  for (let k: i32 = 0; k < n; k++) {
    if (k % 2 === 0) {
      total += k++;
    }
  }
  return total;
}

export function shortCircuit(flag: boolean): number {
  let i = 0;
  const done = flag && i++ > -1;
  return i * 10 + (done ? 1 : 0);
}

export function viaClosure(): number {
  let n = 0;
  const next = (): number => n++;
  next();
  next();
  return n * 10 + next();
}
