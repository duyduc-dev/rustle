// A union of objects told apart by `kind`, with a generic member.

interface Ok<T> {
  kind: "ok";
  value: T;
}

interface Err {
  kind: "err";
  message: string;
}

type Result<T> = Ok<T> | Err;

function parse(t: string): Result<number> {
  if (t.length === 0) {
    return { kind: "err", message: "empty" };
  }
  return { kind: "ok", value: t.length };
}

function unwrap<T>(r: Result<T>, fallback: T): T {
  return r.kind === "ok" ? r.value : fallback;
}

function mapOk<A, B>(r: Result<A>, f: (a: A) => B): Result<B> {
  if (r.kind === "ok") {
    return { kind: "ok", value: f(r.value) };
  }
  return r;
}

export function run(t: string): string {
  const r = parse(t);
  if (r.kind === "ok") {
    return "ok" + r.value;
  }
  return r.message;
}

export function fallback(t: string, n: number): number {
  return unwrap(parse(t), n);
}

export function mapped(t: string): string {
  const r = mapOk(parse(t), (n: number): string => "#" + n);
  return r.kind === "ok" ? r.value : "!" + r.message;
}

export function words(t: string): string {
  const r: Result<string> = t.length > 2 ? { kind: "ok", value: t } : { kind: "err", message: "short" };
  return unwrap(r, "none");
}
