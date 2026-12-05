// `let a = null` with no type: the type comes from what is assigned later in the
// same scope, as in TS.
let a = null;
a = 8;
console.log(a);

let note = undefined;
note = "top";
console.log(note);

// Several kinds assigned: the type is their union, as in TS.
let mixed = null;
mixed = 3;
mixed = "test";
console.log(mixed);

let anything = null;
anything = 3;
anything = "test";
anything = undefined;
console.log(anything);

export function kinds(n: number): string {
  let v = null;
  if (n > 0) v = n * 2;
  if (n > 5) v = "big";
  if (n > 9) v = true;
  return typeof v === "number" ? "number" : typeof v === "string" ? "string" : `${v}`;
}

export function local(n: number): string {
  let found = null;
  for (let i = 0; i < n; i++) {
    if (i === 3) {
      found = "three";
    }
  }
  let flag = null;
  if (n > 5) flag = true;
  let count = undefined;
  if (n > 1) {
    count = n * 2;
  }
  return `${found} ${flag} ${count}`;
}
