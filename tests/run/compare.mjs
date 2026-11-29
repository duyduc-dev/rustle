// Calls each exported function in plain JS (Node strips the TS types) and in the
// Wasm that tsrs built from the same file, and requires identical results.
//
// usage: node compare.mjs <source.ts> <pkg directory> <cases.json>

import { readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [sourcePath, pkgDir, casesPath] = process.argv.slice(2);
const name = basename(sourcePath, ".ts");
const load = (path) => import(pathToFileURL(resolve(path)).href);

const js = await load(sourcePath);
const wasm = await load(join(pkgDir, `${name}.js`));
wasm.initSync({ module: readFileSync(join(pkgDir, `${name}_bg.wasm`)) });
const cases = JSON.parse(readFileSync(casesPath, "utf8"));

const failures = [];
for (const exported of Object.keys(js)) {
  if (!(exported in cases)) failures.push(`no test cases for ${exported}`);
}

let count = 0;
for (const [fn, argumentLists] of Object.entries(cases)) {
  for (const args of argumentLists) {
    count++;
    const expected = js[fn](...args);
    const actual = wasm[fn](...args);
    // Object.is tells -0 from 0 and treats NaN as equal to NaN.
    if (!Object.is(expected, actual)) {
      failures.push(
        `${fn}(${args.join(", ")}): JS returned ${format(expected)}, Wasm returned ${format(actual)}`,
      );
    }
  }
}

function format(value) {
  return Object.is(value, -0) ? "-0" : String(value);
}

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
console.log(`${count} calls match`);
