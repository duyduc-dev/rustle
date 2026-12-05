// A `switch` that names every member of a number enum needs no `default`, nor a
// `return` after it.

enum Color {
  Red,
  Green,
  Blue,
}

enum Level {
  Low = 1,
  Mid = 5,
  High = 10,
}

function rank(c: Color): number {
  switch (c) {
    case Color.Red:
      return 1;
    case Color.Green:
      return 2;
    case Color.Blue:
      return 3;
  }
}

function weight(l: Level): string {
  switch (l) {
    case Level.Low:
    case Level.Mid:
      return "light";
    case Level.High:
      return "heavy";
  }
}

export function ranks(n: number): number {
  const all: Color[] = [Color.Red, Color.Green, Color.Blue];
  return rank(all[n]);
}

export function weights(n: number): string {
  const all: Level[] = [Level.Low, Level.Mid, Level.High];
  return weight(all[n]);
}
