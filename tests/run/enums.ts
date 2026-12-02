// Enums: numbers and texts that have names.

enum Color {
  Red,
  Green = 5,
  Blue,
}

const enum Level {
  Low = -1,
  High = 10,
}

enum Dir {
  Up = "UP",
  Down = "DOWN",
}

enum Flag {
  None = 0,
  Read = 1,
  Write = 2,
  Both = 3,
}

function pick(n: i32): Color {
  if (n === 0) {
    return Color.Red;
  }
  if (n === 1) {
    return Color.Green;
  }
  return Color.Blue;
}

export function describe(n: i32): string {
  const c: Color = pick(n);
  switch (c) {
    case Color.Red:
      return "red";
    case Color.Green:
      return "green";
    default:
      return "other " + Color[c];
  }
}

export function numbers(n: i32): number {
  const c: Color = pick(n);
  return c + 1 + Level.High + Level.Low;
}

export function names(): string {
  return Color[Color.Green] + Color[Color.Blue] + Dir.Up + `${Dir.Down}` + Color.Blue;
}

export function lookup(n: i32): string {
  const name: string | undefined = Color[n];
  return name === undefined ? "none" : name;
}

export function flags(a: i32): number {
  const f: Flag = a === 0 ? Flag.None : Flag.Read;
  return (f | Flag.Write) & Flag.Both;
}

export function compare(n: i32): boolean {
  const c: Color = pick(n);
  return c === Color.Green || c > Color.Green;
}

export function direction(down: boolean): string {
  const d: Dir = down ? Dir.Down : Dir.Up;
  switch (d) {
    case Dir.Up:
      return "went up";
    case Dir.Down:
      return "went down";
  }
  return "?";
}

export function shown(): void {
  console.log(Color.Green, Dir.Up, Level.Low, pick(2));
  console.log([Color.Red, Color.Blue]);
}

export function keyed(): string {
  const m = new Map<Color, string>();
  m.set(Color.Red, "r");
  m.set(pick(2), "b");
  let out = "";
  for (const [k, v] of m) {
    out += `${k}${v}`;
  }
  return out;
}

// An enum as the key of a record: one entry for each member, all there.
export function labelled(n: i32): string {
  const labels: Record<Color, string> = { [Color.Blue]: "b", [Color.Red]: "r", [Color.Green]: "g" };
  const c: Color = pick(n);
  labels[c] = labels[c] + "!";
  labels[Color.Green] += "?";
  const speeds: Record<Dir, number> = { [Dir.Up]: 1, [Dir.Down]: 2 };
  speeds[Dir.Down] *= 5;
  let out = "";
  for (const [key, label] of Object.entries(labels)) {
    out += key + "=" + label + ";";
  }
  return out + Object.keys(speeds).join(",") + Object.values(speeds).join(",") + ("5" in labels);
}
