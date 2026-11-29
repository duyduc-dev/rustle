// Shapes told apart by their `kind`.
interface Circle {
  kind: "circle";
  name: string;
  radius: number;
}

interface Square {
  kind: "square";
  name: string;
  side: number;
}

type Rectangle = { kind: "rectangle"; name: string; width: number; height: number };

type Shape = Circle | Square | Rectangle;

function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle":
      return 3.14159 * shape.radius * shape.radius;
    case "square":
      return shape.side * shape.side;
    case "rectangle":
      return shape.width * shape.height;
  }
}

function describe(shape: Shape): string {
  if (shape.kind === "circle") {
    return `${shape.name}: a circle of radius ${shape.radius}`;
  }
  // `name` is on every member, so it needs no check.
  return `${shape.name}: a ${shape.kind}`;
}

function build(count: i32): Shape[] {
  const shapes: Shape[] = [];
  for (let i: i32 = 0; i < count; i++) {
    if (i % 3 === 0) {
      shapes.push({ kind: "circle", name: `c${i}`, radius: i });
    } else if (i % 3 === 1) {
      shapes.push({ kind: "square", name: `s${i}`, side: i });
    } else {
      shapes.push({ kind: "rectangle", name: `r${i}`, width: i, height: 2 });
    }
  }
  return shapes;
}

export function report(count: i32): string {
  const shapes: Shape[] = build(count);
  let out: string = "";
  for (const shape of shapes) {
    out += `${describe(shape)} (${area(shape)}); `;
  }
  return out;
}

// For the benchmark.
export function totalArea(count: i32, rounds: i32): number {
  const shapes: Shape[] = build(count);
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const shape of shapes) {
      total += area(shape);
    }
  }
  return total;
}

// A tree of expressions: a union that contains itself.
interface Num {
  kind: "num";
  value: number;
}

interface Add {
  kind: "add";
  left: Expr;
  right: Expr;
}

interface Multiply {
  kind: "multiply";
  left: Expr;
  right: Expr;
}

type Expr = Num | Add | Multiply;

function evaluate(expr: Expr): number {
  switch (expr.kind) {
    case "num":
      return expr.value;
    case "add":
      return evaluate(expr.left) + evaluate(expr.right);
    case "multiply":
      return evaluate(expr.left) * evaluate(expr.right);
  }
}

function show(expr: Expr): string {
  switch (expr.kind) {
    case "num":
      return `${expr.value}`;
    case "add":
      return `(${show(expr.left)} + ${show(expr.right)})`;
    default:
      return `${show(expr.left)} * ${show(expr.right)}`;
  }
}

export function calculate(x: number): string {
  const sum: Expr = { kind: "add", left: { kind: "num", value: x }, right: { kind: "num", value: 2 } };
  const product: Expr = { kind: "multiply", left: sum, right: { kind: "num", value: 3 } };
  return `${show(product)} = ${evaluate(product)}`;
}
