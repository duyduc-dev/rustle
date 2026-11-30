// Random operations on a map, also while it is being looped over, in the Wasm
// build of tests/run/maps.ts and in JS.
//
// usage (from the repository root): cargo tsrs build tests/run/maps.ts
//        node tools/fuzz/check_maps.mjs build/maps/pkg <seed>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/maps.js`);
w.initSync({ module: readFileSync(`${dir}/maps_bg.wasm`) });
const js = await import("../../tests/run/maps.ts");

let seed = Number(process.argv[3] ?? 1);
const random = (n) => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) % n;
const different = [];
const calls = 20_000;
for (let i = 0; i < calls; i++) {
  // Few different keys, so that operations often meet.
  const keys = [3, 8, 32][random(3)];
  const text = Array.from({ length: random(250) }, () => String.fromCharCode(32 + random(keys) * 8 + random(8))).join("");
  const expected = js.script(text);
  const actual = w.script(text);
  if (expected !== actual) different.push(`script(${JSON.stringify(text)}): JS ${expected.slice(0, 200)}, Wasm ${actual.slice(0, 200)}`);
}
console.log(`${calls} random scripts, ${different.length} differences`);
console.log(different.slice(0, 4).join("\n"));
process.exit(different.length ? 1 : 0);
