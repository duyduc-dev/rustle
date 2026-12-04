// A union told apart by a boolean: `ok: true` or `ok: false`.

interface Good {
  ok: true;
  value: number;
}
interface Bad {
  ok: false;
  reason: string;
}
type Outcome = Good | Bad;

type Step = { done: true } | { done: false; next: number };

function parse(n: number): Outcome {
  if (n >= 0) return { ok: true, value: n * 2 };
  return { ok: false, reason: `negative ${n}` };
}

function show(r: Outcome): string {
  if (r.ok) {
    return `value ${r.value}`;
  }
  return `error ${r.reason}`;
}

function value(r: Outcome): number {
  return r.ok === true ? r.value : -1;
}

function reason(r: Outcome): string {
  if (r.ok === false) return r.reason;
  return "none";
}

function negated(r: Outcome): string {
  if (!r.ok) return r.reason;
  return `${r.value}`;
}

function advance(s: Step): number {
  return s.done ? 0 : s.next + 1;
}

export function results(n: number): string {
  const r = parse(n);
  return `${show(r)}|${value(r)}|${reason(r)}|${negated(r)}|${r.ok}`;
}

export function steps(n: number): number {
  const s: Step = n > 3 ? { done: true } : { done: false, next: n };
  return advance(s);
}

export function sum(n: number): number {
  let total = 0;
  for (let i = -2; i < n; i++) {
    const r = parse(i);
    if (r.ok) total += r.value;
  }
  return total;
}

export function logged(n: number): string {
  const r = parse(n);
  console.log(r);
  return JSON.stringify(r);
}

export function parsed(text: string): string {
  const r: Outcome = JSON.parse(text);
  return show(r);
}
