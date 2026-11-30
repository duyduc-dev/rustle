// Compares the Wasm build of a random program against its JS oracle.
//
// usage: node check_oracle.mjs <dir written by gen_basic/arrays/objects.py, after `tsrs build fuzz.ts` there>
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const dir = resolve(process.argv[2]);
const load = (p) => import(pathToFileURL(p).href);
const oracle = await load(`${dir}/oracle.mjs`);
const wasm = await load(`${dir}/build/fuzz/pkg/fuzz.js`);
wasm.initSync({ module: readFileSync(`${dir}/build/fuzz/pkg/fuzz_bg.wasm`) });
const cases = JSON.parse(readFileSync(`${dir}/cases.json`, "utf8"));

const run = (f) => {
  try {
    return { value: f() };
  } catch (error) {
    return { error };
  }
};
// Every stop must report a source line; keep the reports off the terminal.
let report = "";
console.error = (m) => { report = String(m); };
let same = 0, stopped = 0, unreported = 0;
const failures = [];
for (const { fn, args: raw, types } of cases) {
  const args = raw.map((a, i) => (typeof a === "string" && types[i] !== "string" ? Number(a) : a));
  const badEntry = args.some((a, i) => types[i] === "i32" && !(Number.isInteger(a) && a >= -2147483648 && a <= 2147483647));
  const expected = badEntry ? { error: new RangeError("entry") } : run(() => oracle[fn](...args));
  report = "";
  const actual = run(() => wasm[fn](...args));
  if (actual.error && !report.startsWith("tsrs stopped at fuzz.ts:")) unreported++;
  if (expected.error && !(expected.error instanceof RangeError)) failures.push(`${fn}: oracle bug ${expected.error}`);
  else if (actual.error && !(actual.error instanceof WebAssembly.RuntimeError)) failures.push(`${fn}: ${actual.error}`);
  else if (expected.error && actual.error) stopped++;
  else if (!expected.error && !actual.error && Object.is(expected.value, actual.value)) same++;
  else failures.push(`${fn}(${raw}): oracle ${expected.error?.message ?? expected.value}, wasm ${actual.error?.message ?? actual.value}`);
}
console.log(`  ${same} identical results, ${stopped} stop in both, ${unreported} stops without a source line, ${failures.length} mismatches`);
if (unreported) process.exitCode = 1;
if (failures.length) {
  console.log(failures.slice(0, 8).join("\n"));
  process.exit(1);
}
