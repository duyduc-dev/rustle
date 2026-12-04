// An interface that is only an index signature is a `Record`.

interface Counts {
  [word: string]: number;
}

interface Names {
  [id: number]: string;
}

function count(words: string[]): Counts {
  const counts: Counts = {};
  for (const w of words) {
    counts[w] = (counts[w] ?? 0) + 1;
  }
  return counts;
}

export function tally(text: string, word: string): number {
  const counts = count(text.split(" "));
  return counts[word] ?? -1;
}

export function keys(text: string): string {
  return Object.keys(count(text.split(" "))).join(",");
}

export function names(n: number): string {
  const names: Names = { 1: "one", 2: "two" };
  names[n] = "n" + n;
  let out = "";
  for (const k in names) {
    out += k + "=" + (names[Number(k)] ?? "") + ";";
  }
  return out;
}
