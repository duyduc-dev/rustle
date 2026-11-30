// Random text and numbers through the number functions of the Wasm build of
// tests/run/numbers.ts, compared with JS.
//
// usage (from the repository root): cargo tsrs build tests/run/numbers.ts
//        node tools/fuzz/check_numbers.mjs build/numbers/pkg <seed>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/numbers.js`);
w.initSync({ module: readFileSync(`${dir}/numbers_bg.wasm`) });
const js = await import("../../tests/run/numbers.ts");

let seed = Number(process.argv[3] ?? 1);
const random = (n) => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) % n;
const one = (list) => list[random(list.length)];
const repeat = (most, pick) => Array.from({ length: random(most + 1) }, pick).join("");
// Text that is often nearly a number.
const text = () => {
  switch (random(4)) {
    case 0:
      return repeat(12, () => one([..."0123456789012345+-..eExXoObB iI\t_,afz", "Infinity", " ", "0x", "0b", "e+", "e-"]));
    case 1:
      return one(["", " ", "-", "+"]) + repeat(25, () => one([..."0123456789"])) + one(["", ".", "." + repeat(25, () => one([..."0123456789"]))]) + one(["", "e" + one(["", "-", "+"]) + random(420), "x", " "]);
    case 2:
      return one(["", "-", "0x", "0o", "0b", "  "]) + repeat(one([8, 20, 40, 300]), () => one([..."0123456789abcdefghijklmnopqrstuvwxyzABZ"]));
    default:
      return one(["0x", "0b", "0o", ""]) + repeat(one([20, 70, 200]), () => one([..."01"]));
  }
};
// Numbers with random bits, and numbers of an everyday size.
const view = new DataView(new ArrayBuffer(8));
const word = () => (random(65536) * 65536 + random(65536)) >>> 0;
const number = () => {
  if (random(2)) {
    view.setUint32(0, word());
    view.setUint32(4, word());
    return view.getFloat64(0);
  }
  return ((random(2000000001) - 1000000000) / 10 ** random(12)) * (random(3) ? 1 : 0.5);
};

const functions = {
  convert: () => [text()],
  float: () => [text()],
  integer: () => [text()],
  based: () => [text(), random(2) ? random(40) - 2 : one([0, 2, 4, 8, 10, 16, 32, 36])],
  fixed: () => [number(), random(random(4) ? 8 : 101)],
  whole: () => [number()],
  kinds: () => [number()],
};
// For other radices than these, JS lets `parseInt` approximate large values, and
// engines do so differently, even between processors.
const exact = [0, 2, 4, 8, 10, 16, 32];
const approximate = (name, [, radix], expected, actual) =>
  name === "based" && !exact.includes(radix) && Math.abs(expected) > 2 ** 53 && Math.abs(actual / expected - 1) < 1e-15;

const names = Object.keys(functions);
const different = [];
const calls = 300_000;
for (let i = 0; i < calls; i++) {
  const name = one(names);
  const args = functions[name]();
  const expected = js[name](...args);
  const actual = w[name](...args);
  if (!Object.is(expected, actual) && !approximate(name, args, expected, actual)) different.push(`${name}(${args.map((a) => JSON.stringify(a) ?? String(a)).join(", ")}): JS ${expected}, Wasm ${actual}`);
}
console.log(`${calls} random calls, ${different.length} differences`);
console.log(different.slice(0, 12).join("\n"));
process.exit(different.length ? 1 : 0);
