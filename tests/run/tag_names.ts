// Members of a union may be told apart by `type`, `tag` and `status`, not only `kind`.

interface Add {
  type: "add";
  by: number;
}
interface Reset {
  type: "reset";
}
type Action = Add | Reset;

interface Ok {
  status: "ok";
  value: number;
}
interface Fail {
  status: "fail";
  reason: string;
}
type Outcome = Ok | Fail;

type Leaf = { tag: "leaf"; n: number };
type Pair = { tag: "pair"; a: number; b: number };
type Tree = Leaf | Pair;

// An ordinary property named `type`: just text.
interface Token {
  type: string;
  text: string;
}

function apply(total: number, action: Action): number {
  switch (action.type) {
    case "add":
      return total + action.by;
    case "reset":
      return 0;
  }
}

function show(o: Outcome): string {
  if (o.status === "ok") {
    return `ok ${o.value}`;
  }
  return `fail ${o.reason}`;
}

function size(t: Tree): number {
  return t.tag === "leaf" ? t.n : t.a + t.b;
}

export function run(n: number): number {
  const actions: Action[] = [{ type: "add", by: n }, { type: "add", by: 2 }, { type: "reset" }, { type: "add", by: 5 }];
  let total = 0;
  for (const a of actions) total = apply(total, a);
  return total;
}

export function outcomes(n: number): string {
  const a: Outcome = n > 0 ? { status: "ok", value: n } : { status: "fail", reason: "neg" };
  return show(a) + "|" + a.status;
}

export function trees(n: number): number {
  const ts: Tree[] = [{ tag: "leaf", n }, { tag: "pair", a: n, b: 2 }];
  return ts.map(size).reduce((t, x) => t + x, 0);
}

export function tokens(n: number): string {
  const t: Token = { type: n > 0 ? "num" : "word", text: `${n}` };
  return `${t.type}:${t.text}`;
}

export function logged(n: number): string {
  const a: Action = n > 0 ? { type: "add", by: n } : { type: "reset" };
  console.log(a);
  return JSON.stringify(a);
}

export function parsed(text: string): number {
  const a: Action = JSON.parse(text);
  return apply(10, a);
}
