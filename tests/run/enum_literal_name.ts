// `Level[1]`: the name of a numeric enum's member, with the number written out.
enum Level {
  Low,
  Mid,
  High = 10,
}

function second(): string {
  return Level[1];
}

function top(): string {
  const name: string = Level[10];
  return name.toUpperCase();
}

export function names(n: number): string {
  // A number that is not written out may name nothing, as in JS.
  const other: string = Level[n] ?? "none";
  return `${second()} ${top()} ${Level[0].length} ${other}`;
}
