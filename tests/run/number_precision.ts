// `toPrecision` and `toExponential`.

export function precision(n: number, digits: number): string {
  return n.toPrecision(digits);
}

export function exponential(n: number, digits: number): string {
  return n.toExponential(digits);
}

export function shortest(n: number): string {
  return n.toExponential();
}

export function plain(n: number): string {
  return n.toPrecision();
}

export function special(): string {
  const nan = 0 / 0;
  const inf = 1 / 0;
  return nan.toPrecision(3) + " " + inf.toExponential(2) + " " + (-inf).toPrecision(1);
}
