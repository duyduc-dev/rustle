// String behavior. Where nothing stops the program, results must equal plain JS.

// ----- Literals -----

export function plain(): string {
  return "hello";
}

export function escapes(): string {
  return "tab\t newline\n quote\" ' back\\ nul\0 end {} \u0007 \x41";
}

export function unicode(): string {
  // Accents, an emoji, a combining mark and a right-to-left override.
  return "héllo 😀 é ‮  ";
}

export function loneSurrogate(): string {
  return "a\uD800b\uDC00";
}

export function replacementCharacter(): string {
  return "�";
}

export function empty(): string {
  return "";
}

// ----- Across the JS boundary -----

export function echo(s: string): string {
  return s;
}

export function wrap(left: string, s: string, right: string): string {
  return left + s + right;
}

export function unitCount(s: string): i32 {
  return s.length;
}

export function longSurrogates(times: i32): string {
  let s: string = "";
  for (let i: i32 = 0; i < times; i++) {
    s += "\uD800";
  }
  return s;
}

// ----- Turning values into text -----

export function showNumber(x: number): string {
  return `${x}`;
}

export function showAll(x: number, n: i32, flag: boolean): string {
  return "x=" + x + " n=" + n + " flag=" + flag;
}

export function addBeforeText(a: number, b: number): string {
  // The first `+` adds numbers, the others join text.
  return a + b + "|" + a + b;
}

export function templates(name: string, n: i32): string {
  return `${name} is ${n} and ${n + 1}, half ${n / 2}${""}`;
}

export function onlyValue(n: i32): string {
  return `${n}`;
}

export function multiline(x: number): string {
  return `first ${x}
second \${x} \` end`;
}

export function constants(): string {
  return `${1e21} ${0.1 + 0.2} ${-0} ${100} ${true} ${1.5e-7}`;
}

// ----- Appending -----

export function build(n: i32): string {
  let s: string = "";
  for (let i: i32 = 0; i < n; i++) {
    s += i % 10;
    s += ",";
  }
  return s;
}

export function appendByAssignment(s: string, n: i32): string {
  let out: string = "<";
  for (let i: i32 = 0; i < n; i++) {
    out = out + s + i;
  }
  return out + ">";
}

export function prepend(s: string, n: i32): string {
  let out: string = "";
  for (let i: i32 = 0; i < n; i++) {
    out = s + out;
  }
  return out;
}

export function appendItself(s: string): string {
  s += s;
  s = s + s;
  s = s + "-" + s;
  s += s.slice(0, 2) + s;
  s = s + s.length;
  return s;
}

export function copiesStayApart(s: string): string {
  let a: string = s;
  const b: string = a;
  a += "!";
  const c: string = a;
  a += "?";
  return `${s}|${a}|${b}|${c}`;
}

export function callerKeepsItsString(s: string): string {
  const longer: string = shout(s);
  return s + " " + longer;
}

function shout(s: string): string {
  s += "!";
  return s;
}

// ----- Comparing, indexing, slicing -----

export function same(a: string, b: string): boolean {
  return a === b;
}

export function different(a: string, b: string): boolean {
  return a !== b + "";
}

export function charAt(s: string, i: i32): string {
  return s[i];
}

export function charAtNumber(s: string, i: number): string {
  return s[i];
}

export function reverse(s: string): string {
  let out: string = "";
  for (let i: i32 = s.length - 1; i >= 0; i--) {
    out += s[i];
  }
  return out;
}

export function countOf(s: string, target: string): i32 {
  let count: i32 = 0;
  for (let i: i32 = 0; i < s.length; i++) {
    if (s[i] === target) {
      count++;
    }
  }
  return count;
}

export function sliceBoth(s: string, a: number, b: number): string {
  return s.slice(a, b);
}

export function sliceFrom(s: string, a: number): string {
  return s.slice(a);
}

export function sliceNothing(s: string): string {
  return s.slice();
}

export function chained(s: string): string {
  return s.slice(1).slice(0, -1)[0] + "abc"[1] + `${s}`.slice(-2) + (s + s).length;
}

export function lengthArithmetic(s: string): number {
  return s.length / 2 + s.length * 3;
}

// A parameter and a function that share names with runtime types.
export function Str(Str: string): string {
  return Str + "Str";
}
