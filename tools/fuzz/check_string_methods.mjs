// Random strings through every string method of the Wasm build of
// tests/run/string_methods.ts, compared with JS.
//
// usage (from the repository root): cargo tsrs build tests/run/string_methods.ts
//        node tools/fuzz/check_string_methods.mjs build/string_methods/pkg <seed>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/string_methods.js`);
w.initSync({ module: readFileSync(`${dir}/string_methods_bg.wasm`) });
const js = await import("../../tests/run/string_methods.ts");

let seed = Number(process.argv[3] ?? 1);
const random = (n) => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) % n;
const one = (list) => list[random(list.length)];
// Few characters, so that searches often find something.
const pool = ["a", "a", "b", "b", "A", " ", " ", ".", "$", "&", "`", "'", "<", "1", "\t", " ", "ß", "Σ", "\ud83d", "\ude00", "😀"];
const text = (longest) => Array.from({ length: random(longest + 1) }, () => one(pool)).join("");
const number = () => one([0, 1, 2, 3, 5, 8, 13, -1, -4, 1.5, -0.5, NaN, 40]);
const count = () => one([0, 1, 2, 3, 7, 1.9, NaN, -0.5]);

const functions = {
  search: () => [text(12), text(3)],
  searchAt: () => [text(12), text(3), number()],
  split: () => [text(14), text(2)],
  trimming: () => [text(8)],
  upper: () => [text(10)],
  lower: () => [text(10)],
  replace: () => [text(12), text(2), text(5)],
  replaceAll: () => [text(12), text(2), text(5)],
  repeat: () => [text(4), count()],
  pad: () => [text(4), number()],
  padWith: () => [text(4), number(), text(3)],
  code: () => [text(6), number()],
  parts: () => [text(8), number(), number()],
  lastFound: () => [text(12), text(3), number()],
  order: () => [text(4), text(4)],
  chained: () => [text(30), random(4)],
};
const names = Object.keys(functions);
const different = [];
const calls = 200_000;
for (let i = 0; i < calls; i++) {
  const name = one(names);
  const args = functions[name]();
  const expected = js[name](...args);
  const actual = w[name](...args);
  if (!Object.is(expected, actual)) different.push(`${name}(${JSON.stringify(args)}): JS ${JSON.stringify(expected)}, Wasm ${JSON.stringify(actual)}`);
}
console.log(`${calls} random calls, ${different.length} differences`);
console.log(different.slice(0, 8).join("\n"));
process.exit(different.length ? 1 : 0);
