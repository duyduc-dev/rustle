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

// Runs in the page: the cases in order, up to the first that throws.
function runCases(names) {
  const stage = document.getElementById("stage");
  const done = [];
  for (const name of names) {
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
    done.push(seen.concat(window.test.reports.splice(0), window.test.errors.splice(0)));
    if (seen.some((text) => String(text).startsWith("threw "))) break;
  }
  return done;
}

const chrome = await browser(dir);
const results = {};
try {
  // Without this, a headless page does not have the focus, and no `focus` or
  // `blur` listener would run.
  await chrome.send("Emulation.setFocusEmulationEnabled", { enabled: true });
  for (const impl of ["js", "wasm"]) {
    results[impl] = [];
    // After a case that throws, the rest run on a fresh page: tsrs gives a stopped
    // program new variables, while a JavaScript module keeps its own.
    while (results[impl].length < names.length) {
      await chrome.open(`/fuzz.html?impl=${impl}`, "() => !!window.test");
      results[impl].push(...(await chrome.inPage(runCases, names.slice(results[impl].length))));
    }
  }
} finally {
  chrome.close();
}

// Where JavaScript throws straight out of a case, tsrs stops with that reason.
function stoppedAlike(js, wasm) {
  const reason = js.length === 1 && String(js[0]).startsWith("threw ") && js[0].slice("threw ".length);
  return !!reason && wasm[0] === "threw unreachable" && String(wasm[1]).endsWith(`: ${reason}`);
}

const failures = names.flatMap((name, i) => {
  const [js, wasm] = [JSON.stringify(results.js[i]), JSON.stringify(results.wasm[i])];
  const same = js === wasm || stoppedAlike(results.js[i], results.wasm[i]);
  return same ? [] : [`${name}\n  JS   ${js.slice(0, 300)}\n  Wasm ${wasm.slice(0, 300)}`];
});
const broken = results.js.filter((seen) => seen.some((text) => String(text).startsWith("threw "))).length;
console.log(`  ${names.length - failures.length} identical, ${failures.length} different (${broken} threw in JS)`);
if (failures.length) console.log(failures.slice(0, 4).join("\n"));
process.exit(failures.length ? 1 : 0);
