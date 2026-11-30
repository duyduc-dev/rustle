// Assigning a variable or property while a loop, a `switch` or a call is
// using what it held. The Rust must not borrow it meanwhile.

type Mode = "a" | "b";
interface Node_ { next: Node_ | null; v: i32; list: i32[]; mode: Mode; }
interface Num { kind: "num"; v: i32; }
interface Str_ { kind: "str"; s: string; }
type U = Num | Str_;

// Through a function, so that TypeScript does not know which one it is.
function either(first: boolean): Mode {
  return first ? "a" : "b";
}

function num(v: i32): U {
  return { kind: "num", v: v };
}

function text_(s: string): U {
  return { kind: "str", s: s };
}

class Holder {
  items: i32[] = [1, 2, 3];
  run(): string {
    let out: string = "";
    for (const v of this.items) { this.items = [v]; out += `${v}`; }
    for (const [i, v] of this.items.entries()) { this.items = []; out += `${i}${v}`; }
    return out;
  }
}

export function run(n: i32): string {
  let out: string = "";
  let a: i32[] = [1, 2, 3];
  for (const v of a) { a = [v]; out += `${v}`; }
  let s: Set<i32> = new Set<i32>([1, 2]);
  for (const v of s) { s = new Set<i32>(); out += `${v}`; }
  let m: Map<string, i32> = new Map<string, i32>();
  m.set("x", 1); m.set("y", 2);
  for (const k of m.keys()) { m = new Map<string, i32>(); out += k; }
  m.set("z", 3);
  for (const v of m.values()) { m = new Map<string, i32>(); out += `${v}`; }
  m.set("w", 4);
  for (const [k, v] of m) { m = new Map<string, i32>(); out += `${k}${v}`; }
  m.set("q", 5);
  for (const [k, v] of m.entries()) { m = new Map<string, i32>(); out += `${k}${v}`; }
  let t: string = "abc";
  for (const c of t) { t = c; out += c; }
  const spread: i32[] = [...a, ...a.map((v: i32): i32 => { a = [v + 1]; return v; }), ...a];
  a.forEach((v: i32): void => { a = [...a, v]; });
  const mapped: i32[] = a.filter((v: i32): boolean => { a = []; return true; });
  let node: Node_ = { next: null, v: 1, list: [1], mode: "a" };
  for (const v of node.list) { node = { next: node, v: v, list: [], mode: "b" }; }
  let mode: Mode = either(n < 100);
  switch (mode) { case "a": mode = "b"; out += mode; break; case "b": break; }
  let word: string = "go";
  switch (word) { case "go": word = "stop"; out += word; break; default: word = ""; }
  let u: U = num(n);
  switch (u.kind) { case "num": out += `${u.v}`; u = text_("now"); break; case "str": break; }
  switch (u.kind) { case "str": { const s2: string = u.s; u = num(1); out += s2; break; } case "num": break; }
  let maybe: Node_ | null = node;
  if (maybe !== null) { for (const v of maybe.list) { maybe = null; } }
  let chain: Node_ | null = node;
  while (chain !== null) { out += `${chain.v}`; chain = chain.next; }
  let list: Node_[] = [node, node];
  for (const item of list) { list = []; item.v += 1; }
  let { v, list: inner }: Node_ = node;
  for (const x of inner) { inner = [x]; v += x; }
  let text: string = "xyz";
  text = text.slice(text.length - 1) + text;
  text += text;
  a = [a.length, ...a];
  return `${out} ${a.join()} ${spread.join()} ${mapped.length} ${node.v} ${mode} ${word} ${text} ${v} ${new Holder().run()}`;
}
