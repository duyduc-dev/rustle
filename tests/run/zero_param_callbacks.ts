// Callbacks of the array methods may leave out parameters they do not use, all the
// way to none.

export function counts(a: number[]): string {
  const mapped = a.map(() => 7);
  const kept = a.filter(() => true);
  const some = a.some(() => false);
  const every = a.every(() => true);
  const found = a.findIndex(() => true);
  let calls = 0;
  a.forEach(() => {
    calls++;
  });
  return `${mapped.join("")}|${kept.length}|${some}|${every}|${found}|${calls}`;
}

export function nested(n: number): number {
  const rows = [1, 2, 3].map(() => [0, 0].map(() => n));
  return rows.length * 10 + rows[0].length + rows[2][1];
}

export function flat(a: string[]): string {
  return a.flatMap(() => ["x", "y"]).join("");
}
