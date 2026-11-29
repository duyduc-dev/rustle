// Code built around closures and array methods, for the benchmark.

function range(length: i32): number[] {
  const values: number[] = [];
  for (let i: i32 = 0; i < length; i++) {
    values.push(i);
  }
  return values;
}

// `filter`, `map` and `reduce` with arrow functions written in place.
export function pipeline(length: i32, rounds: i32): number {
  const values: number[] = range(length);
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    total += values
      .filter((v: number): boolean => v % 3 !== 0)
      .map((v: number): number => v * 2 + round)
      .reduce((sum: number, v: number): number => sum + v, 0);
  }
  return total;
}

// A callback that changes a variable outside it.
export function sumWithForEach(length: i32, rounds: i32): number {
  const values: number[] = range(length);
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    values.forEach((v: number): void => {
      total += v;
    });
  }
  return total;
}

// A function passed in as a value and called in a loop.
function integrate(f: (x: number) => number, from: number, to: number, steps: i32): number {
  const width: number = (to - from) / steps;
  let sum: number = 0;
  for (let i: i32 = 0; i < steps; i++) {
    sum += f(from + (i + 0.5) * width) * width;
  }
  return sum;
}

export function integrateParabola(steps: i32): number {
  const scale: number = 3;
  return integrate((x: number): number => scale * x * x, 0, 10, steps);
}

// Making many small closures and calling each once.
function adder(amount: number): (x: number) => number {
  return (x: number): number => x + amount;
}

export function manyClosures(count: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < count; i++) {
    total = adder(i)(total) % 1000003;
  }
  return total;
}
