// `source`, `flags` and the flag properties of a regular expression.

export function describe(pattern: string, flags: string): string {
  const r = new RegExp(pattern, flags);
  return `${r.source}|${r.flags}|${r.global}|${r.ignoreCase}|${r.multiline}|${r.sticky}|${r.unicode}|${r.dotAll}|${r.hasIndices}`;
}

export function literal(): string {
  const r = /a\/b+(c)?/gi;
  return `${r.source} ${r.flags} ${r.global}`;
}

export function counts(text: string): number {
  const r = /o/g;
  let n = 0;
  if (r.global) n = (text.match(r) ?? []).length;
  return n + r.lastIndex;
}

export function steps(text: string): string {
  const r = /o/g;
  const seen: number[] = [r.lastIndex];
  r.test(text);
  seen.push(r.lastIndex);
  r.test(text);
  seen.push(r.lastIndex);
  return seen.join(",");
}

export function reuse(a: string, b: string): string {
  const r = /o/g;
  const out: string[] = [];
  r.test(a);
  out.push(`${r.lastIndex}`);
  r.lastIndex = 0;
  out.push(`${r.test(b)}${r.lastIndex}`);
  r.lastIndex = 2;
  out.push(`${r.test(b)}${r.lastIndex}`);
  r.lastIndex = 99;
  out.push(`${r.test(b)}${r.lastIndex}`);
  return out.join("|");
}
