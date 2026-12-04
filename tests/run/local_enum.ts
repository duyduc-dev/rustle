// An `enum` written inside a function.

export function pick(n: number): string {
  enum Color {
    Red,
    Green = 5,
    Blue,
  }
  const all: Color[] = [Color.Red, Color.Green, Color.Blue];
  return all[n % 3] === Color.Blue ? "blue" : `${all[n % 3]}`;
}

export function words(n: number): string {
  enum Dir {
    Up = "up",
    Down = "down",
  }
  function flip(d: Dir): Dir {
    return d === Dir.Up ? Dir.Down : Dir.Up;
  }
  return flip(n > 0 ? Dir.Up : Dir.Down);
}
