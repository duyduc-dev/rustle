// `JSON.parse` of tuples, enums and texts such as "a" | "b": what is made must be one
// of the values the type allows.

enum Color {
  Red,
  Green,
  Blue = 5,
}

enum Name {
  A = "a",
  B = "b",
}

type Mode = "on" | "off";

interface Cfg {
  mode: Mode;
  color: Color;
  at: [number, number];
  tags: Name[];
  note: [string, boolean] | null;
}

function show(c: Cfg): string {
  const pair = c.note;
  const note = pair === null ? "-" : pair[0] + pair[1];
  return c.mode + c.color + c.at[0] + "," + c.at[1] + c.tags.length + note;
}

export function config(text: string): string {
  try {
    const c: Cfg = JSON.parse(text);
    return show(c);
  } catch (e) {
    return (e as Error).name + ": " + (e as Error).message;
  }
}

export function mode(text: string): string {
  try {
    const m: Mode = JSON.parse(text);
    return m === "on" ? "yes" : "no";
  } catch (e) {
    return (e as Error).message;
  }
}

export function color(text: string): number {
  try {
    const c: Color = JSON.parse(text);
    return c === Color.Blue ? 100 : c;
  } catch (e) {
    return -(e as Error).message.length;
  }
}

export function pair(text: string): string {
  try {
    const p: [string, number] = JSON.parse(text);
    return p[0] + p[1];
  } catch (e) {
    return (e as Error).message;
  }
}

export function triple(text: string): string {
  try {
    const p: [number, Mode, Color[]] = JSON.parse(text);
    return p[0] + p[1] + p[2].length;
  } catch (e) {
    return (e as Error).message;
  }
}
