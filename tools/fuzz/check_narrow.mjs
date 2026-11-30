// Runs every function a narrow_*.py script got accepted, in JS and in Wasm.
//
// usage: node check_narrow.mjs <work dir of the narrow_*.py run>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const dir = resolve(process.argv[2]);
const js = await import(`${dir}/narrow.ts`);
const wasm = await import(`${dir}/build/narrow/pkg/narrow.js`);
wasm.initSync({ module: readFileSync(`${dir}/build/narrow/pkg/narrow_bg.wasm`) });
const { names, total, using } = JSON.parse(readFileSync(`${dir}/accepted.json`, "utf8"));
let report = "";
console.error = (m) => { report = String(m); };
let same = 0;
const failures = [];
for (const name of names) {
  for (const p of [0, 1, 2, 3, 5, 7, 11]) {
    for (const q of [false, true]) {
      let expected;
      try {
        expected = js[name](p, q);
      } catch (error) {
        // Accepted, yet JS itself dereferences null: the checker was wrong.
        failures.push(`${name}(${p}, ${q}): accepted, but JS throws ${error.message}`);
        continue;
      }
      report = "";
      try {
        const actual = wasm[name](p, q);
        if (Object.is(expected, actual)) same++;
        else failures.push(`${name}(${p}, ${q}): JS ${expected}, Wasm ${actual}`);
      } catch (error) {
        failures.push(`${name}(${p}, ${q}): JS ${expected}, Wasm stopped: ${report || error}`);
      }
    }
  }
}
console.log(`  accepted ${names.length} of ${total} (${using} use the narrowed value); ${same} identical, ${failures.length} failures`);
if (failures.length) {
  console.log(failures.slice(0, 8).join("\n"));
  process.exit(1);
}
