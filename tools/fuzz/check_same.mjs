// Compares the Wasm build of a random program against the same file run as JS.
//
// usage: node check_same.mjs <dir written by gen_closures.py, after `tsrs build fuzz.ts` there>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const dir = resolve(process.argv[2]);
const js = await import(`${dir}/fuzz.ts`);
const wasm = await import(`${dir}/build/fuzz/pkg/fuzz.js`);
wasm.initSync({ module: readFileSync(`${dir}/build/fuzz/pkg/fuzz_bg.wasm`) });
const { calls } = JSON.parse(readFileSync(`${dir}/cases.json`, "utf8"));
let report = ""; console.error = (m) => { report = String(m); };
let same = 0, nan = 0; const bad = []; const distinct = new Set();
for (const [fn, lists] of Object.entries(calls)) for (const args of lists) {
  const e = js[fn](...args); distinct.add(e);
  try { const a = wasm[fn](...args); if (a === e) same++; else bad.push(`${fn}(${args}): JS ${e}\n   Wasm ${a}`); }
  catch (x) { bad.push(`${fn}(${args}): JS ${e}, stopped: ${report || x}`); }
}
console.log(`  ${same} identical (${distinct.size} distinct results), ${bad.length} different`);
if (bad.length) { console.log(bad.slice(0, 6).join("\n")); process.exit(1); }
