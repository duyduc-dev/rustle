// Many random numbers and strings through the Wasm build of tests/run/strings.ts.
//
// usage (from the repository root): cargo tsrs build tests/run/strings.ts
//        node tools/fuzz/check_strings.mjs build/strings/pkg
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
const dir = resolve(process.argv[2]);
const w = await import(`${dir}/strings.js`);
w.initSync({ module: readFileSync(`${dir}/strings_bg.wasm`) });
let seed = 12345;
const random = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 2 ** 32);
const int = (n) => Math.floor(random() * n);
const view = new DataView(new ArrayBuffer(8));
let numbers = 0, bad = [];
const checkNumber = (x) => { numbers++; if (w.showNumber(x) !== `${x}`) bad.push(`number ${x}: ${w.showNumber(x)}`); };
for (let i = 0; i < 200_000; i++) { view.setUint32(0, int(2 ** 32)); view.setUint32(4, int(2 ** 32)); checkNumber(view.getFloat64(0)); }
// Values near the places where JS switches notation.
for (let e = -330; e <= 310; e++) for (const m of [1, 1.5, 9.999999999999999, -2.5, 123456789.987]) checkNumber(m * 10 ** e);
for (let i = 0; i < 50_000; i++) { checkNumber(int(2e6) - 1e6); checkNumber((int(2e9) - 1e9) / 10 ** int(12)); checkNumber(2 ** (40 + int(30)) + int(1000)); }
// Strings made of arbitrary UTF-16 units, weighted towards awkward ones.
const units = () => { const pool = [0, 9, 34, 65, 97, 0x7f, 0xe9, 0x301, 0x2028, 0xd800, 0xdbff, 0xdc00, 0xdfff, 0xfeff, 0xfffd, 0xffff]; return random() < 0.7 ? pool[int(pool.length)] : int(65536); };
const text = () => { let s = ""; const n = int(12); for (let i = 0; i < n; i++) s += String.fromCharCode(units()); return s; };
let strings = 0;
for (let i = 0; i < 100_000; i++) {
  const s = text(), a = int(30) - 15 + (random() < 0.2 ? 0.5 : 0), b = int(30) - 15;
  strings++;
  if (w.echo(s) !== s) bad.push(`echo ${JSON.stringify(s)}`);
  if (w.wrap(s, "|", s) !== s + "|" + s) bad.push(`wrap ${JSON.stringify(s)}`);
  if (w.unitCount(s) !== s.length) bad.push(`length ${JSON.stringify(s)}`);
  if (w.sliceBoth(s, a, b) !== s.slice(a, b)) bad.push(`slice ${JSON.stringify(s)} ${a} ${b}`);
  if (w.reverse(s) !== s.split("").reverse().join("")) bad.push(`reverse ${JSON.stringify(s)}`);
}
for (const n of [4095, 4096, 4097, 200_000]) { const s = "\ud800".repeat(n) + "z"; if (w.echo(s) !== s) bad.push(`long surrogates ${n}`); }
console.log(`${numbers} numbers formatted, ${strings} random strings, failures: ${bad.length}`);
console.log(bad.slice(0, 5).join("\n"));
process.exit(bad.length ? 1 : 0);
