// `? :` in the places it can appear.

interface Item {
  value: i32;
}

export function pick(n: number): string {
  return n > 0 ? "positive" : n < 0 ? "negative" : "zero";
}

export function larger(a: i32, b: i32): i32 {
  const best: i32 = a > b ? a : b;
  return best;
}

// An `i32` beside a `number` gives a `number`, from either side.
export function mixed(i: i32, n: number, first: boolean): number {
  return (first ? i : n) + (first ? n : i) + (first ? 1 : 2.5) + (first ? 3 : i);
}

// What the condition proves holds on the side it chooses.
export function narrowed(n: i32): i32 {
  const item: Item | null = n > 0 ? { value: n } : null;
  const read: i32 = item !== null ? item.value : -1;
  const again: i32 = item === null ? -2 : item.value + 1;
  return read * 1000 + again;
}

export function unions(n: i32): string {
  const mixed: number | string = n > 2 ? n : `small ${n}`;
  const maybe: string | null = n % 2 === 0 ? null : "odd";
  const shown: string = typeof mixed === "string" ? mixed : `big ${mixed}`;
  return `${shown}, ${maybe ?? "even"}`;
}

// Only the chosen side runs.
export function once(n: i32): string {
  const log: string[] = [];
  const note: (text: string) => i32 = (text: string): i32 => {
    log.push(text);
    return log.length;
  };
  let total: i32 = n > 0 ? note("yes") : note("no");
  total += n > 5 ? note("big") : 0;
  return `${total}:${log.reduce((all: string, one: string): string => all + one + ";", "")}`;
}

export function functions(n: i32): i32 {
  const step: (x: i32) => i32 = n > 0 ? (x: i32): i32 => x + n : (x: i32): i32 => x - n;
  const list: i32[] = n > 1 ? [n, n] : [];
  list.push(step(10));
  return list.reduce((sum: i32, x: i32): i32 => sum * 100 + x, 0);
}

export function strings(a: string, b: string, first: boolean): string {
  let kept: string = first ? a : b;
  kept += first ? b : a;
  const same: boolean = (first ? a : b) === a;
  return `${first ? a : b}|${kept}|${same}|${(first ? a : b).length}`;
}

export function conditions(a: boolean, b: boolean, c: boolean): i32 {
  let count: i32 = 0;
  if (a ? b : c) {
    count += 1;
  }
  while ((count < 5 ? a : b) && count < 10) {
    count += a ? 2 : 1;
  }
  return -(c ? count : -count) * (b ? 3 : 4);
}
