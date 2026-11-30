// Runs every function of a gen_dom.py program in headless Chrome, as JS and as
// Wasm. Each starts from the same page. The results and the page afterwards,
// also after clicking what was left, must be the same.
//
// usage: node check_dom.mjs <dir written by gen_dom.py, after `tsrs build fuzz.ts` there>

import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join, resolve } from "node:path";
import { browser, testPage } from "../../tests/dom/chrome.mjs";

const dir = resolve(process.argv[2]);
const root = resolve(import.meta.dirname, "../..");
writeFileSync(join(dir, "tsrs-runtime.mjs"), readFileSync(join(root, "types/tsrs-runtime.mjs")));
writeFileSync(join(dir, "fuzz.mjs"), stripTypeScriptTypes(readFileSync(join(dir, "fuzz.ts"), "utf8")));
writeFileSync(join(dir, "fuzz.html"), testPage("fuzz", '<div id="stage"></div>'));
const names = JSON.parse(readFileSync(join(dir, "cases.json"), "utf8"));

const chrome = await browser(dir);
const results = {};
try {
  // Without this, a headless page does not have the focus, and no `focus` or
  // `blur` listener would run.
  await chrome.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  for (const impl of ["js", "wasm"]) {
    await chrome.open(`/fuzz.html?impl=${impl}`, "() => !!window.test");
    results[impl] = await chrome.inPage((names) => {
      const stage = document.getElementById("stage");
      return names.map((name) => {
        stage.innerHTML =
          '<div id="h0">zero<span id="n0">nest</span></div><div id="h1"><span id="n1">one</span></div><div id="h2">two</div>';
        const seen = [];
        try {
          // What inputs hold is not part of the HTML.
          const look = () =>
            stage.innerHTML + [...stage.querySelectorAll("input")].map((i) => ` [${i.value} ${i.checked}]`).join("");
          seen.push(window.test.program[name]());
          seen.push(look());
          // Twice round, as a listener may add or remove elements.
          for (let round = 0; round < 2; round++) {
            for (const element of [stage, ...stage.querySelectorAll("*")].slice(0, 40)) element.click();
            seen.push(look());
          }
        } catch (error) {
          seen.push(`threw ${error.message}`);
        }
        return seen.concat(window.test.reports.splice(0), window.test.errors.splice(0));
      });
    }, names);
  }
} finally {
  chrome.close();
}

const failures = names.flatMap((name, i) => {
  const [js, wasm] = [JSON.stringify(results.js[i]), JSON.stringify(results.wasm[i])];
  return js === wasm ? [] : [`${name}\n  JS   ${js.slice(0, 300)}\n  Wasm ${wasm.slice(0, 300)}`];
});
const broken = results.js.filter((seen) => seen.some((text) => text.startsWith("threw "))).length;
console.log(`  ${names.length - failures.length} identical, ${failures.length} different (${broken} threw in JS)`);
if (failures.length) console.log(failures.slice(0, 4).join("\n"));
process.exit(failures.length ? 1 : 0);
