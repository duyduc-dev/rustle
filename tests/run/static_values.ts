// `Math.floor` and `Number.isInteger` given where a function is wanted.

export function floors(a: number[]): string {
  return a.map(Math.floor).join(",");
}

export function roots(a: number[]): string {
  return a.map(Math.sqrt).map(Math.round).join(",");
}

export function allWhole(a: number[]): boolean {
  return a.every(Number.isInteger);
}

export function finite(a: number[]): number {
  return a.filter(Number.isFinite).length;
}

export function parsed(a: string[]): number[] {
  return a.map(Number.parseFloat);
}

export function mixed(a: number[]): string {
  return a.map(Math.abs).filter(Number.isSafeInteger).map(String).join("|");
}
