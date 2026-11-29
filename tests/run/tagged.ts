// Unions of objects told apart by `kind`, `switch`, and `type` names. Every
// exported function here must give the same result in Node and in the Wasm build.

type Id = number | string;
type MaybeId = Id | null;
type Names = string[];
type Format = (value: Id) => string;

interface Circle {
  kind: "circle";
  id: Id;
  radius: number;
  tags: Names;
}

interface Square {
  side: number;
  readonly kind: "square";
  id: Id;
  tags: Names;
}

type Triangle = { id: Id; tags: Names; kind: "triangle"; base: number; height: i32 };

// Declared before the unions it uses.
type Shape = Round | Square | Triangle;
type Round = Circle | Dot;

interface Dot {
  kind: "dot";
  id: Id;
  tags: Names;
}

type Maybe = Shape | null;

function make(n: i32): Shape {
  if (n % 4 === 0) {
    return { kind: "circle", id: n, radius: n + 1, tags: ["a"] };
  }
  if (n % 4 === 1) {
    return { side: n, kind: "square", id: `s${n}`, tags: [] };
  }
  if (n % 4 === 2) {
    return { id: n, tags: ["t", "u"], kind: "triangle", base: n, height: n + 1 };
  }
  return { kind: "dot", id: "dot", tags: ["d"] };
}

function maybe(n: i32): Maybe {
  if (n % 5 === 4) {
    return null;
  }
  return make(n);
}

function size(shape: Shape): number {
  switch (shape.kind) {
    case "circle":
      return shape.radius * 3;
    case "square": {
      const side: number = shape.side;
      return side * side;
    }
    case "triangle":
      return (shape.base * shape.height) / 2;
    case "dot":
      return 0;
  }
}

// Cases that share a body, and `default`.
function corners(shape: Shape): i32 {
  switch (shape.kind) {
    case "circle":
    case "dot":
      return 0;
    case "square":
      return 4;
    default:
      return shape.height - shape.height + 3;
  }
}

function category(shape: Shape): string {
  let out: string = "";
  switch (shape.kind) {
    case "square":
      out = `square ${shape.side}`;
      break;
    case "circle":
    default:
      out = `other ${shape.kind} ${shape.id}`;
  }
  return out;
}

// `break` before the end of a case, and a `switch` that matches only sometimes.
function partly(shape: Shape, limit: number): string {
  let out: string = "-";
  switch (shape.kind) {
    case "circle":
      if (shape.radius > limit) {
        out += "big";
        break;
      }
      out += "small";
      break;
    case "square": {
      if (shape.side > limit) {
        break;
      }
      out += "square";
      break;
    }
  }
  return out + "-";
}

// After cases that all return, the rest is what they did not list.
function remaining(shape: Shape): string {
  switch (shape.kind) {
    case "circle":
      return `r${shape.radius}`;
    case "dot":
      return ".";
  }
  const rest: Square | Triangle = shape;
  if (rest.kind === "square") {
    return `side ${rest.side}`;
  }
  return `base ${rest.base} ${rest.height}`;
}

export function shapes(n: i32, limit: number): string {
  let out: string = "";
  for (let i: i32 = 0; i < n; i++) {
    const shape: Shape = make(i);
    out += `${size(shape)} ${corners(shape)} ${category(shape)} ${partly(shape, limit)} ${remaining(shape)};`;
  }
  return out;
}

// `continue` and `break` from inside a `switch`, in each kind of loop.
export function loops(n: i32): string {
  let out: string = "";
  for (let i: i32 = 0; i < n; i++) {
    const shape: Shape = make(i);
    switch (shape.kind) {
      case "circle":
        out += "c";
        continue;
      case "square":
        if (i > 4) {
          break;
        }
        out += "s";
        break;
      default:
        out += "d";
    }
    out += ".";
  }
  out += "|";
  let j: i32 = 0;
  while (j < n) {
    const shape: Shape = make(j);
    j++;
    switch (shape.kind) {
      case "triangle":
        continue;
      case "square":
        if (j > 2) {
          out += "!";
          break;
        }
        continue;
    }
    out += `${j}`;
    if (j > 9) {
      break;
    }
  }
  out += "|";
  const list: Shape[] = [];
  for (let i: i32 = 0; i < n; i++) {
    list.push(make(i));
  }
  for (const shape of list) {
    switch (shape.kind) {
      case "dot": {
        continue;
      }
      case "circle":
        if (shape.radius > 3) {
          break;
        }
        out += "(";
    }
    out += shape.kind;
  }
  out += "|";
  // Loops inside a case, and a `switch` inside a `switch`.
  for (let i: i32 = 0; i < n; i++) {
    const outer: Shape = make(i);
    const inner: Shape = make(i + 1);
    switch (outer.kind) {
      case "circle":
        for (let k: i32 = 0; k < 4; k++) {
          if (k === 1) {
            continue;
          }
          if (k === 3) {
            break;
          }
          out += `${k}`;
        }
        break;
      case "square":
        switch (inner.kind) {
          case "triangle":
            if (i > 3) {
              break;
            }
            out += "T";
            continue;
          default:
            out += "?";
        }
        out += "S";
        break;
      default:
        switch (inner.kind) {
          case "circle":
            break;
          default:
            out += "n";
        }
    }
    out += ",";
  }
  return out;
}

// A case may change the very variable being switched on.
export function reassign(n: i32): string {
  let shape: Shape = make(n);
  let out: string = "";
  for (let i: i32 = 0; i < 6; i++) {
    switch (shape.kind) {
      case "circle":
        out += `c${shape.radius} `;
        shape = make(n + 1);
        break;
      case "square":
        shape = make(n + 2);
        out += "s ";
        break;
      case "triangle":
        shape = make(n + 3);
        out += `${shape.kind} `;
        break;
      case "dot":
        shape = make(i);
    }
  }
  return out;
}

// The same, for a variable that a closure shares.
export function sharedSubject(n: i32): string {
  let shape: Shape = make(n);
  let out: string = "";
  const advance: () => void = (): void => {
    shape = make(out.length);
  };
  for (let i: i32 = 0; i < 5; i++) {
    switch (shape.kind) {
      case "dot":
        out += "dot";
        advance();
        break;
      default:
        advance();
        out += shape.kind;
    }
  }
  return out;
}

export function checks(n: i32): string {
  const shape: Shape = make(n);
  const other: Maybe = maybe(n + 1);
  let out: string = `${shape.kind} ${shape.id} ${shape.tags.length};`;
  const kind: string = shape.kind;
  out += `${kind === "circle"}${"square" !== shape.kind}${shape.kind === kind};`;
  if ("circle" === shape.kind) {
    out += `r${shape.radius}`;
  } else if (shape.kind !== "square") {
    const rest: Triangle | Dot = shape;
    out += `${rest.kind}`;
    if (rest.kind === "triangle") {
      out += `${rest.height + 1}`;
    }
  } else {
    out += `s${shape.side}`;
  }
  if (shape.kind === "circle" && shape.radius > 2) {
    out += "A";
  }
  if (shape.kind !== "circle" || shape.radius > 2) {
    out += "B";
  }
  if (shape.kind === "circle" || shape.kind === "dot") {
    const round: Round = shape;
    out += `C${round.kind}`;
  }
  if (other === null) {
    return out + "null";
  }
  if (other.kind === "square") {
    out += `D${other.side}`;
  }
  const wider: Maybe = other;
  const surely: Shape = wider ?? shape;
  const fallback: Shape = maybe(n + 4) ?? { kind: "dot", id: 0, tags: [] };
  if (wider !== null && wider.kind === "triangle") {
    out += `E${wider.base}`;
  }
  return `${out} ${surely.kind} ${fallback.kind} ${category(other)}`;
}

// Narrowing by assignment, and loops forgetting it.
export function assigned(n: i32): string {
  let shape: Shape = { kind: "square", side: 2, id: 1, tags: [] };
  let out: string = `${shape.side}`;
  const dot: Dot = { kind: "dot", id: "x", tags: [] };
  shape = dot;
  out += `${shape.kind}`;
  let steps: i32 = 0;
  while (shape.kind !== "circle" && steps < 8) {
    shape = make(n + steps);
    steps++;
  }
  if (shape.kind === "circle") {
    out += `found ${shape.radius} after ${steps}`;
  }
  return out;
}

function isRound(shape: Shape): boolean {
  return shape.kind === "circle" || shape.kind === "dot";
}

export function arrays(n: i32): string {
  const list: Shape[] = [];
  for (let i: i32 = 0; i < n; i++) {
    list.push(make(i));
  }
  const round: Shape[] = list.filter(isRound);
  const sizes: number = list.reduce((sum: number, s: Shape): number => sum + size(s), 0);
  const kinds: string[] = list.map((s: Shape): string => s.kind);
  const index: i32 = list.findIndex((s: Shape): boolean => s.kind === "triangle" && s.base > 2);
  let out: string = `${round.length} ${sizes} ${index} `;
  for (const kind of kinds) {
    out += kind;
  }
  const circle: Circle = { kind: "circle", id: "c", radius: 9, tags: [] };
  const mixed: Shape[] = [circle, make(1), { kind: "dot", id: 2, tags: ["z"] }];
  mixed[1] = circle;
  const first: Shape = mixed[0];
  if (first.kind === "circle") {
    first.radius += 1;
    out += ` ${first === circle} ${circle.radius}`;
  }
  const popped: Shape = mixed.pop();
  return `${out} ${popped.kind} ${mixed.length}`;
}

interface Button {
  kind: "button";
  label: Format;
  value: Id | null;
}

interface Input {
  kind: "field";
  label: Format;
  value: Id | null;
}

type Widget = Button | Input;

class Panel {
  items: Widget[];
  focus: Widget | null;
  main: Widget;

  constructor() {
    this.main = { kind: "button", label: (v: Id): string => `[${v}]`, value: "ok" };
    this.items = [this.main];
    this.focus = null;
  }

  add(count: i32): void {
    this.items.push({ kind: "field", label: (v: Id): string => `<${v}${count}>`, value: count });
    this.focus = this.items[this.items.length - 1];
  }

  render(): string {
    let out: string = this.main.label(this.main.value ?? "?");
    for (const item of this.items) {
      out += `${item.kind}${item.label(item.value ?? 0)}`;
    }
    const focus: Widget | null = this.focus;
    if (focus !== null) {
      switch (focus.kind) {
        case "button":
          return out + "B";
        case "field":
          return out + "F" + focus.label("!");
      }
    }
    return out;
  }
}

export function widgets(n: i32): string {
  const panel: Panel = new Panel();
  let out: string = panel.render();
  for (let i: i32 = 0; i < n; i++) {
    panel.add(i);
  }
  return out + panel.render();
}

// A list and a tree, both unions that contain themselves.
interface Nil {
  kind: "nil";
}

interface Cons {
  kind: "cons";
  head: i32;
  tail: List;
}

type List = Cons | Nil;

function range(length: i32): List {
  let list: List = { kind: "nil" };
  for (let i: i32 = 0; i < length; i++) {
    list = { kind: "cons", head: i, tail: list };
  }
  return list;
}

function total(list: List): number {
  let sum: number = 0;
  let current: List = list;
  while (current.kind === "cons") {
    sum += current.head;
    current = current.tail;
  }
  return sum;
}

export function longList(length: i32): number {
  const list: List = range(length);
  return total(list);
}

export function changedList(length: i32): number {
  const list: List = range(length);
  if (list.kind === "cons") {
    list.tail = range(3);
  }
  return total(list);
}

interface Leaf {
  kind: "leaf";
}

interface Branch {
  kind: "branch";
  left: Tree;
  right: Tree;
  value: i32;
}

type Tree = Leaf | Branch;

function grow(depth: i32): Tree {
  if (depth === 0) {
    return { kind: "leaf" };
  }
  return { kind: "branch", left: grow(depth - 1), right: grow(depth - 1), value: depth };
}

function count(tree: Tree): i32 {
  switch (tree.kind) {
    case "leaf":
      return 0;
    case "branch":
      return tree.value + count(tree.left) + count(tree.right);
  }
}

export function trees(depth: i32): i32 {
  return count(grow(depth));
}

// A chain of closures that goes through a union.
interface Step {
  kind: "step";
  next: () => Chain;
}

interface Done {
  kind: "done";
}

type Chain = Step | Done;

export function closureChain(length: i32): i32 {
  let chain: Chain = { kind: "done" };
  for (let i: i32 = 0; i < length; i++) {
    const previous: Chain = chain;
    chain = { kind: "step", next: (): Chain => previous };
  }
  let steps: i32 = 0;
  let current: Chain = chain;
  while (current.kind === "step" && steps < 100) {
    current = current.next();
    steps++;
  }
  return steps;
}

// The `kind` of an object that is not in a union.
export function single(n: i32): string {
  const dot: Dot = { kind: "dot", id: n, tags: [] };
  const kind: string = dot.kind;
  return `${kind} ${dot.kind === "dot"} ${make(n).kind}`;
}

export function aliases(n: i32): string {
  const id: Id = n;
  const none: MaybeId = null;
  const names: Names = ["a", "b"];
  const format: Format = (value: Id): string => `#${value}`;
  return `${format(id)} ${none ?? "-"} ${names.length} ${format("x")}`;
}

// Properties are worked out in the order written.
export function order(n: i32): string {
  const log: string[] = [];
  const shape: Shape = { id: note(log, "id"), kind: "square", side: n, tags: [note(log, "tags")] };
  let out: string = shape.kind;
  for (const entry of log) {
    out += entry;
  }
  return out;
}

function note(log: string[], what: string): string {
  log.push(what);
  return what;
}
