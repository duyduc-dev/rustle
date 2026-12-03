// `exec` and `matchAll`: the match and its groups, one match at a time.

export function pairs(s: string): string {
  const re = /(\w+)=(\d+)/g;
  let out = "";
  let m = re.exec(s);
  while (m !== null) {
    out += m[1] + ":" + m[2] + ";";
    m = re.exec(s);
  }
  return out;
}

export function once(s: string): string {
  const m = /(\d+)-(\d+)/.exec(s);
  if (m === null) {
    return "none";
  }
  return m[0] + "|" + m[1] + "|" + m[2] + "|" + m.length;
}

export function again(s: string): string {
  // Without `g`, each call starts at the beginning.
  const re = /a(.)/;
  const first = re.exec(s);
  const second = re.exec(s);
  return (first === null ? "-" : first[1]) + (second === null ? "-" : second[1]);
}

export function sums(s: string): number {
  let total = 0;
  for (const m of s.matchAll(/(\d+)/g)) {
    total += Number(m[1]);
  }
  return total;
}

export function words(s: string): string[] {
  return [...s.matchAll(/[a-z]+/g)].map((m: string[]): string => m[0]);
}

export function count(s: string): number {
  return Array.from(s.matchAll(/o/g)).length;
}

export function declared(s: string): string {
  const m: RegExpExecArray | null = /(?<year>\d{4})/.exec(s);
  const all: RegExpMatchArray[] = [...s.matchAll(/\d/g)];
  return (m === null ? "no" : m[1]) + all.length;
}
