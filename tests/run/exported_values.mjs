// Compares the exported values of a file run as plain JS (Node strips the types)
// with those of the Wasm that tsrs built from it.
//
// usage: node exported_values.mjs <source.ts> <pkg directory>

import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { basename, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [source, pkg] = process.argv.slice(2);
const name = basename(source, ".ts");
const js = await import(pathToFileURL(resolve(source)).href);
const wasm = await import(pathToFileURL(resolve(join(pkg, `${name}.js`))).href);
await wasm.default({ module_or_path: readFileSync(join(pkg, `${name}_bg.wasm`)) });

let bad = 0;
for (const key of Object.keys(js).filter((key) => typeof js[key] !== "function")) {
  // After `init`, a live binding holds the value, as in JS.
  if (!Object.is(wasm[key], js[key])) {
    console.error(`${key}: JS ${js[key]}, Wasm ${wasm[key]}`);
    bad++;
  }
}
if (wasm.twice() !== js.twice()) {
  console.error("twice differs");
  bad++;
}
if (bad) process.exit(1);
console.log(`${Object.keys(js).length} exports match`);
