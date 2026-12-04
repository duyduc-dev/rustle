// `SyntaxError`, `EvalError` and `URIError`, thrown, caught and asked with `instanceof`.

class BadInput extends SyntaxError {
  constructor(what: string) {
    super("bad " + what);
  }
}

function make(n: number): Error {
  if (n === 0) return new SyntaxError("syntax");
  if (n === 1) return new EvalError("eval");
  if (n === 2) return new URIError("uri");
  if (n === 3) return new BadInput("input");
  return new Error("plain");
}

export function kinds(n: number): string {
  const e = make(n);
  const a = e instanceof SyntaxError ? "S" : "-";
  const b = e instanceof EvalError ? "E" : "-";
  const c = e instanceof URIError ? "U" : "-";
  const d = e instanceof RangeError ? "R" : "-";
  return `${e.name}|${e.message}|${a}${b}${c}${d}`;
}

export function caught(n: number): string {
  try {
    throw make(n);
  } catch (e) {
    if (e instanceof SyntaxError) return "syntax:" + e.message;
    if (e instanceof URIError) return "uri:" + e.message;
    return "other:" + (e as Error).message;
  }
}

export function escapes(n: number): number {
  if (n === 0) throw new EvalError("nobody catches this");
  if (n === 1) throw new URIError("nor this");
  return n;
}

export function decodes(s: string): string {
  try {
    return decodeURIComponent(s);
  } catch (e) {
    if (e instanceof URIError) return "bad:" + e.message + ":" + e.name;
    return "other";
  }
}

function strict(s: string): string {
  return decodeURIComponent(s) + "!";
}

export function passes(s: string): string {
  try {
    return strict(s);
  } catch (e) {
    return e instanceof URIError ? "caller caught" : "other";
  }
}

export function uncaught(s: string): string {
  return strict(s);
}
