// Random arguments for every function of tests/run/array_methods.ts, in its Wasm
// build and in JS.
//
// usage (from the repository root): cargo tsrs build tests/run/array_methods.ts
//        node tools/fuzz/check_array_methods.mjs build/array_methods/pkg <seed>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/array_methods.js`);
w.initSync({ module: readFileSync(`${dir}/array_methods_bg.wasm`) });
const js = await import("../../tests/run/array_methods.ts");

let seed = Number(process.argv[3] ?? 1);
const random = (n) => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) % n;
const one = (list) => list[random(list.length)];
const number = () => one([0, -0, 1, 2, 2.5, 3, -1, 100, 7, NaN, Infinity, -Infinity]);
const position = () => one([0, 1, 2, 3, 5, 8, 40, -1, -3, -40, 1.7, -1.7, NaN, Infinity, -Infinity]);
const text = () => Array.from({ length: random(12) }, () => one(["a", "b", "B", " ", " ", "😀", "￿"])).join("");
const length = () => one([0, 1, 2, 3, 5, 8, 13, 22, 23, 40, 65, 300]);

const functions = {
  search: () => [random(1000), length(), number(), position()],
  searchOthers: () => [text(), position() | 0],
  joining: () => [random(1000), length(), text()],
  slicing: () => [length(), position(), position()],
  joinedUp: () => [random(40)],
  reversing: () => [random(40)],
  finding: () => [random(1000), length(), number()],
  findingOthers: () => [random(5)],
  sorting: () => [random(1000), length()],
  splicing: () => [length(), position(), position()],
  atEnds: () => [length(), position(), position()],
  stable: () => [random(1000), length()],
  sortingText: () => [text()],
  sortInside: () => [random(1000)],
  sumOfLargest: () => [length(), random(10)],
  nonsense: () => [random(1000), length()],
};
const names = Object.keys(functions);
const different = [];
const calls = 100_000;
for (let i = 0; i < calls; i++) {
  const name = one(names);
  const args = functions[name]();
  const expected = js[name](...args);
  const actual = w[name](...args);
  if (!Object.is(expected, actual)) different.push(`${name}(${args.join(", ")}): JS ${JSON.stringify(expected)}, Wasm ${JSON.stringify(actual)}`);
}
console.log(`${calls} random calls, ${different.length} differences`);
console.log(different.slice(0, 8).join("\n"));
process.exit(different.length ? 1 : 0);
