// Random numbers through the bitwise operators of the Wasm build of
// tests/run/operators.ts, compared with JS.
//
// usage (from the repository root): cargo tsrs build tests/run/operators.ts
//        node tools/fuzz/check_operators.mjs build/operators/pkg <seed>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/operators.js`);
w.initSync({ module: readFileSync(`${dir}/operators_bg.wasm`) });
const js = await import("../../tests/run/operators.ts");

let seed = Number(process.argv[3] ?? 1);
const next = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0);
const view = new DataView(new ArrayBuffer(8));
const int = () => (next() % 4 ? next() | 0 : (next() % 80) - 40);
const number = () => {
  switch (next() % 3) {
    case 0:
      view.setUint32(0, next());
      view.setUint32(4, next());
      return view.getFloat64(0);
    case 1:
      return (next() - 2 ** 31) * 2 ** ((next() % 50) - 10);
    default:
      return int() + (next() % 2 ? 0.5 : 0);
  }
};

const functions = {
  whole: () => [int(), int()],
  fractions: () => [number(), number()],
  mixed: () => [number(), int() % 1000],
};
const names = Object.keys(functions);
const different = [];
const calls = 200_000;
for (let i = 0; i < calls; i++) {
  const name = names[next() % names.length];
  const args = functions[name]();
  let actual;
  try {
    actual = w[name](...args);
  } catch (error) {
    // `a + b` in `mixed` is a `number`: nothing here should stop.
    actual = `stopped: ${error.message}`;
  }
  const expected = js[name](...args);
  if (!Object.is(expected, actual)) different.push(`${name}(${args.join(", ")}): JS ${expected}, Wasm ${actual}`);
}
console.log(`${calls} random calls, ${different.length} differences`);
console.log(different.slice(0, 8).join("\n"));
process.exit(different.length ? 1 : 0);
