// `includes`, `indexOf` and `lastIndexOf` on an array of enum members.

enum Color {
  Red,
  Green,
  Blue,
}

enum Word {
  A = "a",
  B = "b",
}

export function has(n: number): boolean {
  const list: Color[] = [Color.Red, Color.Blue];
  return list.includes(n === 0 ? Color.Red : Color.Green);
}

export function where(n: number): number {
  const list = [Color.Red, Color.Blue, Color.Red];
  return list.indexOf(Color.Red) * 10 + list.lastIndexOf(Color.Red) + n;
}

export function texts(n: number): boolean {
  const words: Word[] = [Word.A];
  return words.includes(n > 0 ? Word.A : Word.B);
}
