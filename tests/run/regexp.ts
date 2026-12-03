// Regular expressions: the host's own RegExp does the work, so every answer must
// be JavaScript's.

class Matcher {
  re: RegExp;
  hits: number = 0;
  constructor(pattern: string) {
    this.re = new RegExp(pattern, "i");
  }
  hit(text: string): boolean {
    const found = this.re.test(text);
    if (found) {
      this.hits += 1;
    }
    return found;
  }
}

function starts(re: RegExp, text: string): boolean {
  return re.test(text);
}

export function tests(text: string): boolean {
  return /^[a-z]+\d*$/i.test(text);
}

export function replaced(text: string): string {
  return [
    text.replace(/o/g, "0"),
    text.replace(/(\w+) (\w+)/, "$2 $1"),
    text.replace(/x/, "y"),
    text.replace(/(?<first>\w)/, "[$<first>]"),
    text.replace(/a|e/g, "$&$&"),
  ].join("|");
}

export function replacedAll(text: string): string {
  return text.replaceAll(/a/g, "b");
}

export function splitting(text: string): string[] {
  return text.split(/\s*,\s*/);
}

export function wordCount(text: string): number {
  let count = 0;
  for (const word of text.split(/\s+/)) {
    if (word.length > 0) {
      count += 1;
    }
  }
  return count;
}

export function allMatches(text: string): string {
  const found = text.match(/\d+/g);
  return found === null ? "none" : found.join(",");
}

export function firstMatch(text: string): string {
  const found = text.match(/(\d+)-(\d+)/);
  if (found === null) {
    return "none";
  }
  return found.length + ":" + found[0] + ":" + found[1] + ":" + found[2];
}

export function searching(text: string): number {
  return text.search(/b+/);
}

export function sticky(text: string): string {
  const re = /a/g;
  const first = re.test(text);
  const second = re.test(text);
  const third = re.test(text);
  return "" + first + second + third;
}

export function sharedState(text: string): string {
  const re = /a/g;
  return "" + starts(re, text) + starts(re, text);
}

export function dynamic(pattern: string, text: string): boolean {
  return new RegExp(pattern).test(text);
}

export function flagged(text: string): string {
  const upper = new RegExp("HELLO", "i").test(text);
  const multi = /^b$/m.test(text);
  const dotall = /a.b/s.test(text);
  return "" + upper + multi + dotall;
}

export function unicode(text: string): string {
  const emoji = /\u{1F600}/u.test(text);
  const length = text.replace(/./gu, "x").length;
  return "" + emoji + length;
}

export function inObjects(text: string): number {
  const m = new Matcher("a+");
  m.hit(text);
  m.hit(text + "A");
  m.hit("zzz");
  return m.hits;
}

export function trimmed(text: string): string {
  return text.replace(/^\s+|\s+$/g, "");
}
