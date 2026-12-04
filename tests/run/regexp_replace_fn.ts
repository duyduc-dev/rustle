// `replace` and `replaceAll` with a function: it gets the match as text.

export function shout(s: string): string {
  return s.replace(/a/g, (m) => m.toUpperCase());
}

export function firstOnly(s: string): string {
  return s.replace(/\d+/, (m) => `<${m}>`);
}

export function twice(s: string): string {
  const re = /o/g;
  return s.replaceAll(re, (m) => m + m);
}

export function counted(s: string): string {
  let n = 0;
  return s.replace(/x/g, (_m) => String(++n));
}

export function typed(s: string): string {
  return s.replace(/[aeiou]/g, (m: string): string => m.charCodeAt(0).toString());
}
