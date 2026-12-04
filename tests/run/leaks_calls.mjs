// Calls one exported function many times and checks that the Wasm memory stops
// growing: what each call makes must have been freed. The first calls are
// allowed their peak.
//
// usage: node leaks_calls.mjs <pkg directory> <name> <function> <argument> <calls> <largest growth in MB>
import "../../types/tsrs-runtime.mjs";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [dir, name, fn, argument, calls, limit] = process.argv.slice(2);
const pkg = resolve(dir);
const m = await import(pathToFileURL(join(pkg, `${name}.js`)).href);
const wasm = m.initSync({ module: readFileSync(join(pkg, `${name}_bg.wasm`)) });
const mb = () => wasm.memory.buffer.byteLength / 1048576;

for (let i = 0; i < 10; i++) m[fn](Number(argument));
const start = mb();
for (let i = 0; i < Number(calls); i++) m[fn](Number(argument));
const growth = mb() - start;
console.log(`${fn}: memory grew ${growth.toFixed(1)} MB (limit ${limit} MB)`);
if (growth > Number(limit)) {
  console.error("what each call makes was not freed");
  process.exit(1);
}
