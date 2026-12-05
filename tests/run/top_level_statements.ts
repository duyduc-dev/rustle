// Statements at the top level run in order when the program loads, with the
// variables that are declared around them.
const x = 5;
console.log(x);

let total = 0;
const names: string[] = [];

for (let i = 0; i < x; i++) {
  total += i;
}

names.push("first");

if (total > 5) {
  names.push("big");
} else {
  names.push("small");
}

try {
  throw new Error("boom");
} catch (e) {
  names.push(e instanceof Error ? e.message : "?");
}

function bump(by: number): number {
  total += by;
  return total;
}

bump(100);
total = total + 1;

export function summary(): string {
  return `${total} ${names.join(",")}`;
}

export function again(n: number): number {
  return bump(n);
}
