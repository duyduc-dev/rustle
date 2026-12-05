// A field called `kind` may hold a union of texts, like any other field. An interface
// whose `kind` is one literal is still a member of a tagged union.

type TokenKind = "num" | "op" | "paren";

interface Token {
  kind: TokenKind;
  text: string;
}

interface Node {
  kind: "num" | "op";
  value: number;
}

type Shape = { kind: "circle"; r: number } | { kind: "square"; w: number };

function area(s: Shape): number {
  return s.kind === "circle" ? s.r * s.r * 3 : s.w * s.w;
}

function weigh(t: Token): number {
  switch (t.kind) {
    case "num":
      return 1;
    case "op":
      return 2;
    case "paren":
      return 3;
  }
}

export function tokens(): number {
  const list: Token[] = [
    { kind: "num", text: "1" },
    { kind: "op", text: "+" },
    { kind: "paren", text: "(" },
  ];
  let sum = 0;
  for (const t of list) sum += weigh(t);
  return sum + list.filter((t) => t.kind === "op").length * 10;
}

export function nodes(n: number): string {
  const a: Node = { kind: n > 0 ? "num" : "op", value: n };
  a.kind = "op";
  return `${a.kind}:${a.value}`;
}

export function shapes(): number {
  const all: Shape[] = [
    { kind: "circle", r: 2 },
    { kind: "square", w: 3 },
  ];
  return all.reduce((a, s) => a + area(s), 0);
}
