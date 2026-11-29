// Calls each exported function in plain JS (Node strips the TS types) and in the
// Wasm that tsrs built from the same file.
//
// The cases file has two parts:
//   calls: both must return identical results
//   stops: the Wasm must stop with an error (JS has no `i32` to overflow)
//
// usage: node compare.mjs <source.ts> <pkg directory> <cases.json>

import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [sourcePath, pkgDir, casesPath] = process.argv.slice(2);
const name = basename(sourcePath, ".ts");
const load = (path) => import(pathToFileURL(resolve(path)).href);

const js = await load(sourcePath);
const wasm = await load(join(pkgDir, `${name}.js`));
wasm.initSync({ module: readFileSync(join(pkgDir, `${name}_bg.wasm`)) });
const { calls, stops = {} } = JSON.parse(readFileSync(casesPath, "utf8"));

// JSON cannot hold NaN, Infinity or -0, so they are written as {"num": "NaN"}.
const decode = (args) => args.map((arg) => (arg?.num === undefined ? arg : Number(arg.num)));

const failures = [];
for (const exported of Object.keys(js)) {
  if (!(exported in calls)) failures.push(`no test cases for ${exported}`);
}

let stopCount = 0;
for (const [fn, argumentLists] of Object.entries(stops)) {
  for (const args of argumentLists) {
    stopCount++;
    try {
      const result = wasm[fn](...decode(args));
      failures.push(`${fn}(${args.join(", ")}): expected Wasm to stop, but it returned ${result}`);
    } catch (error) {
      if (!(error instanceof WebAssembly.RuntimeError)) {
        failures.push(`${fn}(${args.join(", ")}): unexpected error ${error}`);
      }
    }
  }
}

// These run after the stops, which also shows the module keeps working.
let callCount = 0;
for (const [fn, argumentLists] of Object.entries(calls)) {
  for (const args of argumentLists) {
    callCount++;
    const expected = js[fn](...decode(args));
    const actual = wasm[fn](...decode(args));
    // Object.is tells -0 from 0 and treats NaN as equal to NaN.
    if (!Object.is(expected, actual)) {
      failures.push(
        `${fn}(${show(args)}): JS returned ${format(expected)}, Wasm returned ${format(actual)}`,
      );
    }
  }
}

function format(value) {
  if (typeof value === "string") return show(value);
  return Object.is(value, -0) ? "-0" : String(value);
}

/** Readable and short, even for unusual or very long strings. */
function show(value) {
  const text = JSON.stringify(value);
  return text.length > 80 ? `${text.slice(0, 80)}... (${text.length} characters)` : text;
}

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exit(1);
}
console.log(`${callCount} calls match, ${stopCount} stop as expected`);
