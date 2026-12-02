// `Record<string, V>`, `Object.keys` and `Object.values`.

export function wordCounts(text: string): string {
  const counts: Record<string, i32> = {};
  for (const word of text.split(" ")) {
    counts[word] = (counts[word] ?? 0) + 1;
  }
  let out = "";
  for (const word of Object.keys(counts)) {
    out += word + "=" + (counts[word] ?? 0) + ";";
  }
  return out;
}

// Keys that are array indexes come first, in numeric order, as in JS.
export function order(): string {
  const r: Record<string, string> = { b: "x", "2": "y" };
  r["10"] = "z";
  r["a"] = "w";
  r["1"] = "v";
  return Object.keys(r).join(",") + "|" + Object.values(r).join(",");
}

export function total(a: i32, b: i32): number {
  const r: Record<string, number> = { first: a, second: b };
  let sum = 0;
  for (const value of Object.values(r)) {
    sum += value;
  }
  return sum;
}

export function missing(key: string): string {
  const r: Record<string, string> = { known: "yes" };
  return r[key] ?? "none";
}

export function overwrite(): number {
  const r: Record<string, number> = {};
  r["a"] = 1;
  r["a"] = 2;
  return Object.keys(r).length * 10 + (r["a"] ?? 0);
}
