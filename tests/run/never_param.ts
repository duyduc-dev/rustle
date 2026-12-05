// `assertNever(x: never)`: the way to make `tsc` check that every case is handled.
type Shape = { kind: "circle"; r: number } | { kind: "square"; side: number };
type Size = "small" | "large";

function assertNever(x: never): never {
  throw new Error("unexpected value");
}

function unreachable(value: never, where: string): never {
  throw new Error(`unreachable in ${where}: ${value}`);
}

function area(s: Shape): number {
  switch (s.kind) {
    case "circle":
      return 3 * s.r * s.r;
    case "square":
      return s.side * s.side;
    default:
      return assertNever(s);
  }
}

function weight(size: Size): number {
  if (size === "small") return 1;
  if (size === "large") return 10;
  return assertNever(size);
}

function label(size: Size): string {
  switch (size) {
    case "small":
      return "S";
    case "large":
      return "L";
    default:
      return unreachable(size, "label");
  }
}

export function circle(r: number): number {
  return area({ kind: "circle", r });
}

export function square(side: number): number {
  return area({ kind: "square", side });
}

export function sizes(large: boolean): number {
  return weight(large ? "large" : "small");
}

export function labels(large: boolean): string {
  return label(large ? "large" : "small");
}
