// `Object.hasOwn`, `hasOwnProperty` and string `concat`.

export function own(k: string): string {
  const r: Record<string, number> = { a: 1, b: 2 };
  return `${Object.hasOwn(r, k)}|${r.hasOwnProperty(k)}|${k in r}`;
}

export function joined(a: string, b: string): string {
  return a.concat(b) + a.concat() + a.concat("-", b, "!");
}
