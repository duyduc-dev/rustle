// Changes the case of every Unicode character, and of random text, in the Wasm
// build of tests/run/string_methods.ts, and compares with JS.
//
// usage (from the repository root): cargo tsrs build tests/run/string_methods.ts
//        node tools/fuzz/check_unicode.mjs build/string_methods/pkg
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const dir = resolve(process.argv[2]);
const w = await import(`${dir}/string_methods.js`);
w.initSync({ module: readFileSync(`${dir}/string_methods_bg.wasm`) });

const different = [];
function check(text) {
  if (w.upper(text) !== text.toUpperCase()) different.push(["upper", text]);
  if (w.lower(text) !== text.toLowerCase()) different.push(["lower", text]);
  if (w.trimming(text) !== `[${text.trim()}][${text.trimStart()}][${text.trimEnd()}]`) different.push(["trim", text]);
}
let characters = 0;
for (let code = 0; code <= 0x10ffff; code++) {
  characters++;
  check(String.fromCodePoint(code));
}
// A letter's lower case may depend on its neighbors.
let seed = 5;
const random = (n) => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) % n;
const pool = ["Σ", "σ", "ς", "Α", "α", " ", ".", "'", "́", "­", "İ", "I", "ß", "ﬁ", "\ud800", "\udc00", "😀", "1", "-", ":"];
const texts = 100_000;
for (let i = 0; i < texts; i++) {
  let text = "";
  for (let n = random(8); n >= 0; n--) text += pool[random(pool.length)];
  check(text);
}
const points = (text) => [...text].map((c) => `U+${c.codePointAt(0).toString(16).toUpperCase().padStart(4, "0")}`).join(" ");
console.log(`${characters} characters and ${texts} random texts, ${different.length} differences`);
for (const [what, text] of different.slice(0, 20)) console.log(`  ${what} ${points(text)}`);
process.exit(different.length ? 1 : 0);
