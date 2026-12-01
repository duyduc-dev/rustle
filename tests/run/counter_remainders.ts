// `%` of a whole number by a whole number written out, done on integers. The
// sign follows the left side, also for zero: `-4 % 2` is `-0`.

// `1 / x` tells `0` from `-0`.
function shown(x: number): string {
  return `${x}/${1 / x}`;
}

export function counting(from: number, to: number): string {
  const found: string[] = [];
  for (let i = -6; i < to; i++) {
    if (i >= from) {
      found.push(`${shown(i % 3)} ${shown(i % -2)} ${shown((i + 1) % 4)} ${shown((i - 7) % 1)}`);
    }
  }
  return found.join();
}

export function falling(from: i32): string {
  let out: string = "";
  for (let i = 5; i > from; i -= 3) {
    out += shown(i % 5) + shown(i % -1);
  }
  return out;
}

// `%` of two `i32` values stays an `i32`, which has no `-0`: no case here
// gives it.
export function integers(n: i32): string {
  const x: i32 = n;
  const a: number = x % 4;
  let b: number = 0;
  b += x % -3;
  return `${shown(a)} ${shown(b)} ${shown((x + 2) % 7)} ${shown((x % 5) + 1)} ${shown(x % 2147483647)}`;
}

export function sums(n: number): number {
  let total: number = 0;
  for (let i = 0; i < n; i++) {
    total += i % 7;
    total += i % 2147483647;
  }
  return total;
}

// Neither side is changed: the divisor is not written out.
export function other(n: i32, by: i32): string {
  let out: string = "";
  for (let i = -3; i < n; i++) {
    out += shown(i % by) + shown(i % 0) + shown(i % 2.5);
  }
  return out;
}
