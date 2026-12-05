// Destructuring at the top level: each name is a variable of the file.
const a = 4;

const { a: v, b } = { a: 1, b: "x" };
const [first, second] = [10, 20];
const { p: { q } } = { p: { q: 5 } };
console.log(a, v, b, first, q);

export function sum(): number {
  return a + v + first + second + q;
}

export function label(): string {
  return `${b}${v}`;
}
