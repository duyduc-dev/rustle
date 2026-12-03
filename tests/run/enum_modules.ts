// An enum declared in one file and used in another: as a value, a type, a
// `switch` label and the key of a `Record`.

import { Color, Dir as Way, opposite, warm } from "./enum_modules/palette.ts";
import type { Color as Hue } from "./enum_modules/palette.ts";

function name(c: Hue): string {
  switch (c) {
    case Color.Red:
      return "red";
    case Color.Green:
      return "green";
    default:
      return "blue";
  }
}

export function describe(n: i32): string {
  const c: Color = n === 0 ? Color.Red : n === 1 ? Color.Green : Color.Blue;
  return `${name(c)} ${c} ${warm(c)}`;
}

export function flip(up: boolean): string {
  const d: Way = up ? Way.Up : Way.Down;
  return `${d} -> ${opposite(d)}`;
}

export function keyed(): string {
  const r: Record<Color, string> = { [Color.Red]: "r", [Color.Green]: "g", [Color.Blue]: "b" };
  return r[Color.Green] + r[Color.Blue];
}
