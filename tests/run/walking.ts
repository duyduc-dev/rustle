// Going through strings, and through arrays with their positions.

type Mode = "on" | "off";

interface Item {
  name: string;
  count: i32;
}

export function letters(text: string): string {
  let out: string = "";
  for (const letter of text) {
    out += `[${letter}:${letter.length}]`;
  }
  const spread: string[] = [...text];
  const all: string[] = Array.from(text);
  const seen: Set<string> = new Set([...text]);
  const mixed: string[] = ["<", ...text, ">"];
  return `${out} ${spread.length} ${all.join("|")} ${seen.size} ${mixed.join("")} ${text.length}`;
}

export function changing(text: string): string {
  // The string gone through is the one there at the start.
  let word: string = text;
  let out: string = "";
  for (const letter of word) {
    word += letter;
    out += letter;
    if (out.length > 10) {
      break;
    }
  }
  const mode: Mode = text.length > 2 ? "on" : "off";
  for (let letter of mode) {
    letter += letter;
    out += letter;
  }
  return `${out} ${word}`;
}

export function numbered(n: i32): string {
  const items: i32[] = [];
  for (let i: i32 = 0; i < n; i++) {
    items.push(i * 10);
  }
  let out: string = "";
  let total: i32 = 0;
  for (const [at, value] of items.entries()) {
    if (at === 1) {
      continue;
    }
    total += at + value;
    out += `${at}=${value};`;
    if (items.length < n + 3) {
      items.push(at);
    }
    if (at > 20) {
      break;
    }
  }
  const things: Item[] = [{ name: "a", count: n }, { name: "b", count: 2 }];
  const later: (() => string)[] = [];
  for (let [at, thing] of things.entries()) {
    thing.count += at;
    later.push((): string => `${at}${thing.name}${thing.count}`);
    at += 100;
  }
  const shown: string = later.map((f: () => string): string => f()).join();
  for (const [at, text] of ["x", "y"].entries()) {
    switch (text) {
      case "x":
        out += `x${at}`;
        continue;
      default:
        out += `y${at}`;
    }
  }
  // The loop goes through the array it started with, whatever the name holds.
  let held: i32[] = [1, 2, 3];
  for (const [at, value] of held.entries()) {
    held = [at, value];
    out += `;${value}`;
  }
  return `${out} ${total} ${shown} ${items.join()} ${held.join()}`;
}
