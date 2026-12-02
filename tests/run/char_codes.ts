// `String.fromCharCode` and `charCodeAt`.

export function letter(code: number): string {
  return String.fromCharCode(code);
}

export function pair(a: i32, b: i32): string {
  return String.fromCharCode(a, b);
}

export function none(): string {
  return String.fromCharCode();
}

export function shifted(text: string, by: i32): string {
  let out = "";
  for (let i = 0; i < text.length; i++) {
    out += String.fromCharCode(text.charCodeAt(i) + by);
  }
  return out;
}

export function alphabet(count: i32): string {
  let out = "";
  for (let i = 0; i < count; i++) {
    out += String.fromCharCode(97 + (i % 26));
  }
  return out;
}

export function lengthOf(code: number): number {
  return String.fromCharCode(code).length;
}
