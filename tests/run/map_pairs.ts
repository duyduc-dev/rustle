// A map as a list of [key, value] pairs.

function counts(text: string): Map<string, number> {
  const m = new Map<string, number>();
  for (const w of text.split(" ")) {
    m.set(w, (m.get(w) ?? 0) + 1);
  }
  return m;
}

export function sorted(text: string): string {
  const pairs = [...counts(text).entries()].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]));
  return pairs.map(([word, n]) => `${word}=${n}`).join(",");
}

export function spread(text: string): number {
  const all = [...counts(text)];
  return all.length * 100 + all[0][1];
}

export function fromMap(text: string): string {
  return Array.from(counts(text)).map((p) => p[0]).join("");
}

export function fromEntries(text: string): number {
  return Array.from(counts(text).entries()).reduce((t, [, n]) => t + n, 0);
}

export function looped(text: string): string {
  let out = "";
  for (const pair of counts(text)) {
    out += pair[0] + pair[1];
  }
  for (const [k, v] of counts(text).entries()) {
    out += k + v;
  }
  return out;
}

export function emptyMap(n: number): number {
  return [...new Map<string, number>().entries()].length + n;
}
