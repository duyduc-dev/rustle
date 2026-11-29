// Constructs where a naive translation to Rust would change behavior. The run
// test calls every exported function in both plain JS and the generated Wasm.

// ----- Operators -----

export function precedence(a: number, b: number, c: number): number {
  return a - (b - c) + ((a + b) * c) / (a - -b);
}

export function grouping(a: number, b: number, c: number): number {
  // Floating point addition is not associative.
  return a + (b + c);
}

export function comparisonChain(a: number, b: number, c: number): boolean {
  return a < b === b < c;
}

export function logic(a: boolean, b: boolean): boolean {
  return (a || b) && !(a && b);
}

export function negate(a: number): number {
  return -(-(-a));
}

export function remainder(a: number, b: number): number {
  let x: number = a;
  x %= b;
  return x + (a % b);
}

export function compound(a: number): number {
  let x: number = a;
  x += x;
  x -= 3;
  x *= x;
  x /= 7;
  x++;
  ++x;
  x--;
  return x;
}

export function literals(x: number): number {
  return x + 1_000_000 + 0xff + 1e21 + 1.5e-7 + 0.1;
}

export function huge(): number {
  return 1e999;
}

export function negativeZero(x: number): number {
  return -x * 0;
}

// ----- Loops -----

export function continueInFor(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    if (i % 3 === 0) {
      continue;
    }
    total += i;
  }
  return total;
}

export function breakAndContinue(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    if (i % 2 === 0) {
      continue;
    }
    if (i > 7) {
      break;
    }
    total = total * 10 + i;
  }
  return total;
}

export function nestedLoops(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    for (let j: number = 0; j < n; j++) {
      if (j === i) {
        continue;
      }
      if (j > 4) {
        break;
      }
      total += i * 10 + j;
    }
    let k: number = 0;
    while (true) {
      k++;
      if (k < 3) {
        continue;
      }
      break;
    }
    if (i === 3) {
      continue;
    }
    total += k;
  }
  return total;
}

export function bodyShadowsCounter(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    let i: number = 100;
    total += i;
  }
  return total;
}

export function bodyShadowsCounterWithContinue(n: number): number {
  let total: number = 0;
  for (let i: number = 0; i < n; i++) {
    let i: number = 100;
    total += i;
    if (total > 0) {
      continue;
    }
  }
  return total;
}

export function forWithoutParts(n: number): number {
  let i: number = 0;
  for (;;) {
    if (i >= n) {
      return i;
    }
    i++;
  }
}

export function forWithAssignment(n: number): number {
  let i: number = 0;
  let total: number = 0;
  for (i = 2; i < n; i += 3) total += i;
  return total * 1000 + i;
}

export function twoCounters(n: number): number {
  let total: number = 0;
  for (let i: number = 0, step: number = 2; i < n; i += step) {
    total += i;
  }
  return total;
}

// ----- Scopes, branches, calls -----

export function shadowing(n: number): number {
  let x: number = n;
  {
    let x: number = 2;
    x *= 3;
    n += x;
  }
  if (n > 0) {
    const x: number = 5;
    n += x;
  }
  return x * 1000 + n;
}

export function elseIf(n: number): number {
  if (n < 0) {
    return -1;
  } else if (n === 0) {
    return 0;
  } else if (n < 10) {
    return 1;
  } else {
    return 2;
  }
}

export function reassignedParams(n: number, flag: boolean): number {
  n += 1;
  flag = !flag;
  if (flag) {
    return n;
  }
  return -n;
}

export function callsLaterFunction(n: number): boolean {
  doNothing();
  return isEven(n);
}

function isEven(n: number): boolean {
  if (n === 0) {
    return true;
  }
  return isOdd(n - 1);
}

function isOdd(n: number): boolean {
  if (n === 0) {
    return false;
  }
  return isEven(n - 1);
}

function doNothing(): void {
  return;
}

// ----- Names that are special in Rust -----

export function match(type: number, self: number, None: boolean): number {
  const mut: number = type + self;
  if (None) {
    return loop(mut);
  }
  return mut;
}

function loop(fn: number): number {
  return fn * 2;
}

export function Some(crate: number): number {
  return crate + 1;
}

export function self(ret: number): number {
  return ret + 2;
}

export function main(wasm: number): number {
  return wasm + 3;
}
