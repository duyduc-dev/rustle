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

// `in` and `delete`.
export function membership(key: string): string {
  const r: Record<string, i32> = { a: 1, b: 2 };
  r["10"] = 3;
  let out = "";
  out += (key in r) + ";";
  delete r["a"];
  out += ("a" in r) + ";" + ("10" in r) + ";" + Object.keys(r).join(",");
  return out;
}

export function removal(): string {
  const r: Record<string, string> = {};
  for (const word of ["x", "y", "z", "y"]) {
    r[word] = word + word;
  }
  delete r["y"];
  delete r["missing"];
  r["y"] = "again";
  return Object.keys(r).join(",") + "|" + Object.values(r).join(",");
}

// Keys that are numbers: JavaScript turns them into text.
export function keyed(key: number): string {
  const r: Record<number, string> = {};
  r[3] = "c";
  r[key] = "k";
  r[1] = "a";
  r[2.5] = "h";
  return Object.keys(r).join(",") + "|" + Object.values(r).join(",") + "|" + (key in r) + (7 in r);
}

export function numbered(): string {
  const r: Record<number, string> = { 10: "ten", 2: "two", 1: "one" };
  r[0] = "zero";
  delete r[2];
  const counts: Record<i32, i32> = {};
  for (const n of [5, 3, 5, 5, 3, 9]) {
    counts[n] = (counts[n] ?? 0) + 1;
  }
  return Object.keys(r).join(",") + "|" + Object.values(r).join(",") + "|" + Object.keys(counts).join(",") + "|" + Object.values(counts).join(",");
}

// A key that is a union of texts: exactly these keys, all there.
type Color = "red" | "green" | "blue";

export function palette(first: Color): string {
  const hex: Record<Color, string> = { blue: "#00f", red: "#f00", green: "#0f0" };
  hex[first] = hex[first] + "!";
  hex.green += "?";
  const tally: Record<Color, number> = { red: 0, green: 0, blue: 0 };
  tally[first] += 2;
  tally.blue += 1;
  return Object.keys(hex).join(",") + "|" + Object.values(hex).join(",") + "|" + Object.values(tally).join(",") + "|" + ("blue" in hex) + ("pink" in hex);
}

// `record.name` on a record with any key, as in TS.
export function dotted(): string {
  const r: Record<string, number> = {};
  r.apple = 3;
  r.pear = (r.apple ?? 0) + 1;
  delete r.apple;
  return Object.keys(r).join() + "|" + (r.pear ?? -1) + (r.apple ?? -1);
}

// Printing a record: a plain object, as in Node. Nested ones too.
interface Crate {
  label: string;
  items: Record<string, i32>;
}

export function show(): void {
  const r: Record<string, i32> = { b: 1, a: 2 };
  r["10"] = 3;
  r["my-key"] = 4;
  console.log(r);
  console.log([r, {}]);
  const counts: Record<number, string> = { 5: "five", 1: "one" };
  console.log(counts, Object.keys(counts));
  const fixed: Record<Color, i32> = { red: 1, green: 2, blue: 3 };
  console.log(fixed);
  const crate: Crate = { label: "x", items: { z: 26 } };
  console.log(crate);
  const nested: Record<string, Record<string, i32>> = { outer: { inner: 1 }, other: {} };
  console.log(nested);
}

// `Object.entries`: the pairs in the order of `Object.keys`.
export function listed(): string {
  const r: Record<string, i32> = { b: 1, a: 2 };
  r["10"] = 3;
  r["2"] = 4;
  let out = "";
  for (const [key, value] of Object.entries(r)) {
    out += key + "=" + value + ";";
  }
  const fixed: Record<Color, i32> = { blue: 3, red: 1, green: 2 };
  for (const [color, number] of Object.entries(fixed)) {
    out += color + number;
    delete_nothing();
  }
  const numbered: Record<number, string> = { 9: "n", 1: "o" };
  for (const [key, text] of Object.entries(numbered)) {
    out += `[${key}:${text}]`;
  }
  return out;
}

function delete_nothing(): void {}

// `record[key] += v` on a key that is there.
export function bumped(words: string): string {
  const counts: Record<string, number> = {};
  for (const word of words.split(" ")) {
    counts[word] = 0;
  }
  for (const word of words.split(" ")) {
    counts[word] += 1;
    counts[word] *= 2;
  }
  const labels: Record<string, string> = { a: "x" };
  labels.a += "y";
  labels["a"] += "z";
  return Object.values(counts).join(",") + (labels.a ?? "");
}

// A missing key stops, where JS would give `NaN`.
export function bumpedMissing(key: string): number {
  const counts: Record<string, number> = { a: 1 };
  counts[key] += 1;
  return counts[key] ?? -1;
}
