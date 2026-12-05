// A union that may be null and undefined: a member converts in with two layers.
let top: number | string | null | undefined = null;
top = 3;
console.log(top);
top = undefined;
console.log(top);

export function pick(n: number): string {
  let v: number | string | null | undefined = null;
  if (n === 1) v = 7;
  if (n === 2) v = "two";
  if (n === 3) v = undefined;
  return v === null ? "null" : v === undefined ? "undefined" : `${v}`;
}
