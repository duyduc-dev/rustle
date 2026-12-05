// `Object.keys` and `Object.values` of a text enum: its names and its members.

enum Dir {
  Up = "up",
  Down = "down",
  Left = "left",
}

export function names(): string {
  return Object.keys(Dir).join(",");
}

export function values(): string {
  return Object.values(Dir)
    .map((d) => `${d}`)
    .join(",");
}

export function count(): number {
  return Object.values(Dir).length;
}

function label(d: Dir): string {
  return d === Dir.Up ? "^" : "-";
}

export function labels(): string {
  const out: string[] = [];
  for (const d of Object.values(Dir)) out.push(label(d));
  return out.join("");
}

export function parse(s: string): number {
  return Object.values(Dir).findIndex((d) => `${d}` === s);
}

export function valid(s: string): boolean {
  return Object.keys(Dir).includes(s);
}
