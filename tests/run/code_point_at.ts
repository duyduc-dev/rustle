// `s.codePointAt(i)`: a number, or `undefined` past the end.

export function first(s: string): number {
  return s.codePointAt(0) ?? -1;
}

export function at(s: string, i: number): number {
  return s.codePointAt(i) ?? -1;
}

export function missing(s: string, i: number): boolean {
  return s.codePointAt(i) === undefined;
}

export function codes(s: string): string {
  const out: number[] = [];
  let i = 0;
  while (i < s.length) {
    const code = s.codePointAt(i) ?? 0;
    out.push(code);
    i += code > 65535 ? 2 : 1;
  }
  return out.join(",");
}

export function lone(): number {
  return "\uD83D".codePointAt(0) ?? -1;
}
