// A Date turned into text, and compared with `<`.

function nothing(): number {
  return 0 / 0;
}

export function order(a: number, b: number): string {
  const x = new Date(a);
  const y = new Date(b);
  return `${x < y}${x <= y}${x > y}${x >= y}`;
}

export function invalid(a: number): string {
  const x = new Date(nothing());
  const y = new Date(a);
  return `${x < y}${x > y}${x <= x}${x >= x}`;
}

export function formats(ms: number): string {
  const d = new Date(ms);
  return [
    d.toString(),
    d.toDateString(),
    d.toTimeString(),
    d.toUTCString(),
    d.toLocaleString(),
    d.toLocaleDateString(),
    d.toLocaleTimeString(),
  ].join("|");
}

export function locales(ms: number): string {
  const d = new Date(ms);
  return d.toLocaleDateString("en-US") + "|" + d.toLocaleDateString("de-DE") + "|" + d.toLocaleTimeString("en-GB") + "|" + d.toLocaleString("fr-FR");
}

export function joined(ms: number): string {
  const d = new Date(ms);
  return "at " + d + ` / ${d}`;
}

export function badDate(): string {
  const d = new Date(nothing());
  return d.toString() + d.toDateString() + d.toUTCString() + d.toLocaleString();
}

export function newest(a: number, b: number, c: number): number {
  const dates = [new Date(a), new Date(b), new Date(c)];
  let best = dates[0];
  for (const d of dates) {
    if (d > best) {
      best = d;
    }
  }
  return best.getTime();
}
