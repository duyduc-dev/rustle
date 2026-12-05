// `let a = null;` with nothing assigned is accepted, as in TS: it is always null.
let a = null;
console.log(a);

let b = undefined;
console.log(b === undefined);

export function never(): string {
  let c = null;
  return c === null ? "null" : "set";
}
