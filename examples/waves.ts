// Code built on `Math`, for the benchmark.

// `sin` and `cos` are computed in Rust. The result is cut to whole thousandths,
// as their last digit may differ from JS.
export function sumWaves(count: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < count; i++) {
    const x: number = i * 0.001;
    total += Math.sin(x) * Math.cos(x * 0.5);
  }
  return Math.round(total * 1000);
}

// `sqrt`, `floor`, `abs`, `min` and `max` are Wasm instructions or close to it.
export function distances(count: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < count; i++) {
    const dx: number = (i % 1000) - 500;
    const dy: number = (i % 777) - 388;
    const length: number = Math.sqrt(dx * dx + dy * dy);
    total += Math.min(Math.max(Math.floor(length), Math.abs(dx)), 600);
  }
  return total;
}

// A power with a shortcut: `**` with other powers calls JavaScript.
export function powers(count: i32): number {
  let total: number = 0;
  for (let i: i32 = 0; i < count; i++) {
    total += (i % 100) ** 0.5;
  }
  return total;
}
