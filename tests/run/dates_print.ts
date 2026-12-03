// A Date shown by `console.log` and `JSON.stringify`, as JavaScript does.

interface Event {
  name: string;
  at: Date;
  until: Date | null;
}

function nothing(): number {
  return 0 / 0;
}

export function logs(ms: number): number {
  const d = new Date(ms);
  console.log(d);
  console.log("at", d, 5);
  console.log([d, new Date(ms + 1000)]);
  const e: Event = { name: "launch", at: d, until: null };
  console.log(e);
  const f: Event = { name: "end", at: d, until: new Date(0) };
  console.log(f);
  console.log(new Date(nothing()));
  return 1;
}

export function json(ms: number): string {
  const d = new Date(ms);
  const e: Event = { name: "x", at: d, until: null };
  return JSON.stringify(d) + JSON.stringify([d]) + JSON.stringify(e) + JSON.stringify(new Date(nothing()));
}

export function sameDate(ms: number): boolean {
  const d = new Date(ms);
  const list: Date[] = [d];
  list[0].setTime(ms + 5);
  console.log(d, list);
  return d.getTime() === ms + 5;
}
