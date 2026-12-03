// Enums that another file imports.

export enum Color {
  Red,
  Green = 5,
  Blue,
}

export enum Dir {
  Up = "UP",
  Down = "DOWN",
}

export function warm(c: Color): boolean {
  return c === Color.Red;
}

export function opposite(d: Dir): Dir {
  return d === Dir.Up ? Dir.Down : Dir.Up;
}
