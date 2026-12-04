// A type of number literals, `1 | 2 | 3`, is a number for tsrs: the file is valid TS, so `tsc` checks the values.

type Dice = 1 | 2 | 3 | 4 | 5 | 6;
type Sign = -1 | 0 | 1;
type Level = 0 | 1 | 2;

interface Roll {
  die: Dice;
  bonus?: Level;
}

function name(d: Dice): string {
  switch (d) {
    case 1:
      return "one";
    case 6:
      return "six";
    default:
      return "some";
  }
}

function signOf(n: number): Sign {
  if (n > 0) return 1;
  if (n < 0) return -1;
  return 0;
}

export function dice(n: number): string {
  const d: Dice = n % 2 === 0 ? 2 : 6;
  const r: Roll = { die: d };
  const r2: Roll = { die: 1, bonus: 2 };
  return `${name(d)} ${name(r.die)} ${d * 2} ${r2.bonus ?? 0} ${r2.die}`;
}

export function signs(n: number): number {
  const s = signOf(n);
  const all: Sign[] = [signOf(-5), signOf(0), s];
  let total = 0;
  for (const x of all) total += x;
  return total * 10 + s;
}

export function levels(n: number): string {
  const l: Level = 1;
  const ls: Level[] = [0, l, 2];
  return `${ls.length}${ls[2]}${n > 0 ? l : 0}`;
}
