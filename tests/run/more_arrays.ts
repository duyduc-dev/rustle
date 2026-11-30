// `flatMap`, `reduceRight`, `Array.from` and `findLast`.

type Mode = "on" | "off";

export function flatten(n: i32): string {
  const items: i32[] = [];
  for (let i: i32 = 0; i < n; i++) {
    items.push(i);
  }
  const doubled: i32[] = items.flatMap((v: i32): i32[] => [v, v * 10]);
  const odd: i32[] = items.flatMap((v: i32, at: i32): i32[] => (at % 2 === 1 ? [v] : []));
  const words: string[] = ["a b", "", "c d e"].flatMap((line: string): string[] => line.split(" "));
  const none: string[][] = [["x"]].flatMap((v: string[]): string[][] => []);
  // Each result is copied when it is given.
  const shared: i32[] = [];
  const grown: i32[] = items.flatMap((v: i32): i32[] => {
    shared.push(v);
    return shared;
  });
  // The array may change while it is gone through.
  const changing: i32[] = [1, 2, 3];
  const seen: i32[] = changing.flatMap((v: i32): i32[] => {
    changing.push(v);
    if (v === 1) {
      changing.splice(1, 1);
    }
    return [v];
  });
  return `${doubled.join()} ${odd.join()} ${words.join("|")} ${none.length} ${grown.join()} ${seen.join()} ${changing.join()}`;
}

export function backwards(n: i32): string {
  const items: string[] = "abcdefg".slice(0, n).split("");
  const joined: string = items.reduceRight((all: string, item: string): string => all + item, ">");
  const placed: string = items.reduceRight((all: string, item: string, at: i32): string => `${all}${at}${item}`, "");
  const sum: number = [1.5, 2, n].reduceRight((total: number, v: number, at: number): number => total * 10 + v + at, 0);
  const changing: i32[] = [1, 2, 3, 4, 5];
  const seen: string = changing.reduceRight((all: string, v: i32): string => {
    changing.push(v);
    if (v === 5) {
      changing.splice(1, 5);
    }
    return all + v;
  }, "");
  return `${joined} ${placed} ${sum} ${seen} ${changing.join()}`;
}

export function copies(text: string): string {
  const words: Set<string> = new Set(text.split(" "));
  const counts: Map<string, i32> = new Map();
  for (const word of words) {
    counts.set(word, word.length);
  }
  const list: string[] = Array.from(words);
  const keys: string[] = Array.from(counts.keys());
  const values: i32[] = Array.from(counts.values());
  const copy: string[] = Array.from(list);
  copy.push("end");
  const modes: Set<Mode> = new Set<Mode>(["on", "off", "on"]);
  const plain: string[] = Array.from(modes);
  const wider: string[] = [...modes, "other"];
  return `${list.join("|")} ${keys.length} ${values.join()} ${copy.length} ${list.length} ${plain.join()} ${wider.join()}`;
}

interface Entry {
  name: string;
  score: i32;
}

export function lastOnes(n: i32): string {
  const items: i32[] = [1, 2, 3, 4, 5].map((v: number): i32 => (v < n ? 1 : 2));
  const entries: Entry[] = [{ name: "a", score: n }, { name: "b", score: 2 }, { name: "c", score: n }];
  const found: Entry | null = entries.findLast((e: Entry): boolean => e.score === n) ?? null;
  const missing: Entry | null = entries.findLast((e: Entry): boolean => e.score > 100) ?? null;
  const maybe: (i32 | null)[] = [1, null, n];
  const empty: i32 | null = maybe.findLast((v: i32 | null, at: i32): boolean => at === 1) ?? null;
  const name: string = entries.findLast((e: Entry, at: i32): boolean => at < n)?.name ?? "-";
  const at: i32 = items.findLastIndex((v: i32): boolean => v === 1);
  const none: i32 = items.findLastIndex((v: i32, i: i32): boolean => i > 10);
  const changing: i32[] = [1, 2, 3];
  const stable: i32 = changing.findLastIndex((v: i32): boolean => {
    changing.push(v);
    return v === 1;
  });
  return `${found?.name ?? "-"} ${missing === null} ${empty === null} ${name} ${at} ${none} ${stable} ${changing.join()}`;
}
