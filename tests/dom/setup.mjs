// The pages under test, written into the work folder, and the browser that opens
// them.

import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join, resolve } from "node:path";
import { browser, testPage } from "./chrome.mjs";

const root = resolve(import.meta.dirname, "../..");
const programs = {
  page: join(root, "tests/dom/page.ts"),
  stops: join(root, "tests/dom/stops.ts"),
  cycles: join(root, "tests/dom/cycles.ts"),
  rows: join(root, "tests/dom/rows.ts"),
  counter: join(root, "examples/counter.ts"),
  todo: join(root, "examples/todo.ts"),
};

/** The expected start of the report for the line marked `// stop: <marker>`. */
export function at(marker) {
  const lines = readFileSync(programs.stops, "utf8").split("\n");
  return `tsrs stopped at stops.ts:${lines.findIndex((l) => l.endsWith(`// stop: ${marker}`)) + 1}: `;
}

/** Writes the pages into `work` and opens a browser on them. */
export async function setup(work) {
  writeFileSync(join(work, "tsrs-runtime.mjs"), readFileSync(join(root, "types/tsrs-runtime.mjs")));
  for (const [name, source] of Object.entries(programs)) {
    writeFileSync(join(work, `${name}.mjs`), stripTypeScriptTypes(readFileSync(source, "utf8")));
    const body = `<div id="app"></div><p id="host">host</p><svg id="vector"></svg>
<div id="outer"><span id="inner">in</span></div>`;
    writeFileSync(join(work, `${name}.html`), testPage(name, body));
  }
  const chrome = await browser(work);
  const open = (name, impl) => chrome.open(`/${name}.html?impl=${impl}`, "() => !!window.test");
  return { chrome, open };
}
