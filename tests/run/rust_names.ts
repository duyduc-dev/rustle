// Names that only Rust uses may be declared: `Result`, `Option`, `Box`, `Cell`, `Field`.

interface Ok {
  ok: true;
  value: number;
}
interface Err {
  ok: false;
  message: string;
}
type Result = Ok | Err;

interface Option {
  some: boolean;
  amount: number;
}

class Box {
  constructor(public inner: number) {}
  double(): number {
    return this.inner * 2;
  }
}

interface Cell {
  row: number;
  col: number;
}

interface Field {
  name: string;
}

// A function may share its name with a type, as in TypeScript.
function Cell(row: number, col: number): Cell {
  return { row, col };
}

function Str(n: number): number {
  return n * 3;
}

function divide(a: number, b: number): Result {
  if (b === 0) return { ok: false, message: "zero" };
  return { ok: true, value: a / b };
}

export function run(a: number, b: number): string {
  const r = divide(a, b);
  const o: Option = { some: r.ok, amount: a };
  const c: Cell = Cell(a, b);
  const f: Field = { name: "f" + c.row };
  const boxed = new Box(a);
  const text = r.ok ? `${r.value}` : r.message;
  return `${text}|${o.some}|${o.amount}|${f.name}|${boxed.double()}|${Str(c.col)}`;
}
