// The third parameter of an array callback is the array itself.

export function unique(xs: number[]): number[] {
  return xs.filter((x, i, arr) => arr.indexOf(x) === i);
}

export function neighbours(xs: number[]): number[] {
  return xs.map((x, i, arr) => x + (i > 0 ? arr[i - 1] : 0) + (i + 1 < arr.length ? arr[i + 1] : 0));
}

export function lastOnes(xs: string[]): string {
  let out = "";
  xs.forEach((x, i, all) => {
    if (i === all.length - 1) out += x.toUpperCase();
    else out += x;
  });
  return out;
}

export function running(xs: number[]): number {
  return xs.reduce((total, x, i, arr) => total + x * arr.length + i, 0);
}

export function anyBigger(xs: number[]): boolean {
  return xs.some((x, _i, arr) => x > arr.length) && xs.every((x, _i, arr) => x >= 0 && arr.length > 0);
}

export function find(xs: number[]): number {
  return xs.findIndex((x, i, arr) => i > 0 && x === arr[i - 1]);
}

export function computed(n: number): number[] {
  return Array.from({ length: n }, (_, i) => i * 2).filter((x, i, arr) => arr[arr.length - 1 - i] > x);
}
