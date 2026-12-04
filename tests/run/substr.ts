// `s.substr(start, length)`: a start from the end, and a length, not an end.

export function pieces(s: string): string {
  return [s.substr(1), s.substr(1, 2), s.substr(-2), s.substr(-3, 2), s.substr(2, 0), s.substr(9, 1)].join("|");
}

export function clamp(s: string, a: number, n: number): string {
  return s.substr(a, n) + "/" + s.substr(a);
}
