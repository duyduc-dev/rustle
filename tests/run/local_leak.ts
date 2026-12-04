// A local function that calls itself, called many times: what it holds is freed
// after each call, as long as it is only called and never handed on.

export function sumTo(n: number): number {
  const weights: number[] = [];
  for (let i = 0; i < 10000; i++) weights.push(i);
  function go(k: number): number {
    return k <= 0 ? weights[0] : k + go(k - 1);
  }
  return go(n);
}

export function sumArrow(n: number): number {
  const weights: number[] = [];
  for (let i = 0; i < 10000; i++) weights.push(i);
  const go = (k: number): number => (k <= 0 ? weights[0] : k + go(k - 1));
  return go(n);
}

// Handed on: it must live as long as the one who holds it.
export function counter(): number {
  return makeCounter()(3);
}

function makeCounter(): (k: number) => number {
  function go(k: number): number {
    return k <= 0 ? 0 : 1 + go(k - 1);
  }
  return go;
}

// Used inside a closure that outlives the call.
export function later(n: number): number {
  const keep = wrap(n);
  return keep();
}

function wrap(n: number): () => number {
  function go(k: number): number {
    return k <= 1 ? 1 : k * go(k - 1);
  }
  return (): number => go(n);
}
