// `===` on two dates asks if they are the same object, as in JavaScript: two dates
// of the same time are not equal.

class Event {
  at: Date;
  constructor(at: Date) {
    this.at = at;
  }
}

export function same(ms: number): string {
  const a = new Date(ms);
  const b = new Date(ms);
  const c = a;
  return `${a === b}${a !== b}${a === c}${a !== c}${a.getTime() === b.getTime()}`;
}

export function inLists(ms: number): string {
  const a = new Date(ms);
  const list: Date[] = [a, new Date(ms)];
  const e = new Event(a);
  return `${list[0] === a}${list[1] === a}${e.at === list[0]}${e.at === list[1]}`;
}

export function mutated(ms: number): string {
  const a = new Date(ms);
  const b = a;
  b.setTime(ms + 1);
  return `${a === b}${a.getTime() === ms + 1}`;
}

export function chosen(ms: number, first: boolean): number {
  const a = new Date(ms);
  const b = new Date(ms + 1);
  const pick = first ? a : b;
  return pick === a ? 1 : 2;
}
