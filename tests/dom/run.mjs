// Runs DOM programs in headless Chrome.
//
// - page.ts and examples/counter.ts run as plain JS and as Wasm. After every
//   step both pages must look the same.
// - stops.ts checks what a stop does to the page.
// - The pages that `tsrs build` generates are loaded and used.
//
// usage: node run.mjs <work dir>, after `tsrs build` of those three files there.
// Set CHROME to the browser binary if it is not at the macOS default.

import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
import { join, resolve } from "node:path";
import { browser, testPage } from "./chrome.mjs";

const work = resolve(process.argv[2]);
const root = resolve(import.meta.dirname, "../..");

// ----- The pages -----

const programs = {
  page: join(root, "tests/dom/page.ts"),
  stops: join(root, "tests/dom/stops.ts"),
  counter: join(root, "examples/counter.ts"),
};
writeFileSync(join(work, "tsrs-runtime.mjs"), readFileSync(join(root, "types/tsrs-runtime.mjs")));
for (const [name, source] of Object.entries(programs)) {
  writeFileSync(join(work, `${name}.mjs`), stripTypeScriptTypes(readFileSync(source, "utf8")));
  const body = `<div id="app"></div><p id="host">host</p><svg id="vector"></svg>
<div id="outer"><span id="inner">in</span></div>`;
  writeFileSync(join(work, `${name}.html`), testPage(name, body));
}

const chrome = await browser(work);
const { inPage } = chrome;
const open = (name, impl) => chrome.open(`/${name}.html?impl=${impl}`, "() => !!window.test");

// Steps, all run inside the page.
const call = (name, ...args) =>
  inPage((name, args) => {
    try {
      return { result: window.test.program[name](...args) ?? null };
    } catch (error) {
      return { error: String(error) };
    }
  }, name, args);
const click = (text) =>
  inPage((text) => {
    const button = [...document.querySelectorAll("button")].findLast((b) => b.textContent === text);
    if (!button) return false;
    button.click();
    return true;
  }, text);
const look = () => inPage(() => document.body.innerHTML.replace(/<script[^]*<\/script>/, ""));
const text = (selector) => inPage((selector) => document.querySelector(selector).textContent, selector);
const seen = () => inPage(() => ({ reports: window.test.reports, errors: window.test.errors }));

const failures = [];
let checks = 0;
function equal(what, actual, expected) {
  checks++;
  const [a, e] = [JSON.stringify(actual), JSON.stringify(expected)];
  if (a === e) return;
  // Show where two long texts start to differ.
  let at = 0;
  while (a[at] === e[at]) at++;
  const from = Math.max(0, at - 60);
  failures.push(`${what}\n  expected ${e.slice(from, at + 120)}\n  actual   ${a.slice(from, at + 120)}`);
}

// ----- JS against Wasm -----

const scripts = {
  page: [
    ["call", "main"], ["click", "row 0"], ["click", "row 2"], ["click", "row 2"], ["click", "row 1"],
    ["click", "more"], ["click", "more"], ["click", "extra 1"], ["click", "extra 2"], ["click", "twice"],
    ["click", "remove"], ["call", "read", "host"], ["call", "write", "host", "n", 50], ["call", "read", "host"],
    ["call", "read", "app"], ["call", "read", "nowhere"], ["call", "write", "app", "all", 2], ["call", "main"],
    ["click", "row 1"],
  ],
  counter: [
    ["call", "main"], ["click", "+"], ["click", "+"], ["click", "-"], ["click", "reset"], ["click", "+"],
  ],
};

async function trace(name, impl) {
  await open(name, impl);
  const steps = [];
  for (const [kind, target, ...args] of scripts[name]) {
    const outcome = kind === "call" ? await call(target, ...args) : await click(target);
    steps.push({ step: `${kind} ${target}`, outcome, page: await look() });
  }
  return { steps, ...(await seen()) };
}

// ----- Stops -----

const sourceLines = readFileSync(programs.stops, "utf8").split("\n");
const at = (marker) => `tsrs stopped at stops.ts:${sourceLines.findIndex((l) => l.endsWith(`// stop: ${marker}`)) + 1}: `;

async function stopTests() {
  // Writes made one after another reach the page once.
  await open("stops", "wasm");
  const writes = () =>
    inPage(() => {
      const observer = new MutationObserver(() => {});
      observer.observe(document.getElementById("host"), { childList: true });
      window.test.program.burst(100);
      return [observer.takeRecords().length, document.getElementById("host").textContent];
    });
  equal("100 assignments in a row", await writes(), [1, "99"]);

  // A stop inside a listener.
  await call("main");
  await click("count");
  await click("count");
  equal("counting", await text("output"), "2");
  await click("stop");
  // The assignment made before the stop is on the page, as in JS.
  equal("text before the stop", await text("output"), "about to stop");
  let { reports, errors } = await seen();
  equal("the report", reports, [`${at("index")}index 3 is out of range for length 0`]);
  equal("one error", errors.length, 1);
  await click("count");
  await click("stop");
  equal("listeners are off", [await text("output"), (await seen()).errors.length], ["about to stop", 1]);
  // A fresh instance: new listeners work and old ones stay off.
  await inPage(() => (document.getElementById("app").id = "old"));
  await inPage(() => document.body.insertAdjacentHTML("beforeend", '<div id="app"></div>'));
  equal("main runs again", await call("main"), { result: null });
  await click("count");
  equal("the new page works", await text("#app output"), "1");
  await inPage(() => document.querySelector("#old button").click());
  equal("the old page stays off", [await text("#old output"), (await seen()).errors.length], ["about to stop", 1]);

  // Too many nested calls inside a listener.
  await open("stops", "wasm");
  await call("main");
  await click("overflow");
  ({ reports, errors } = await seen());
  equal("one report for an overflow", reports.length, 1);
  equal("what it says", /^tsrs stopped.*(did not finish|too deep)/.test(reports[0]), true);
  await click("count");
  equal("listeners are off after an overflow", await text("output"), "0");

  // The same in an exported function: noticed by the next call.
  await open("stops", "wasm");
  await call("main");
  const cut = await call("overflow");
  equal("the overflow reaches the caller", "error" in cut, true);
  await call("poke", "!");
  ({ reports } = await seen());
  equal("noticed", reports.at(-1)?.includes("did not finish") || reports.at(-1)?.includes("too deep"), true);
  await click("count");
  equal("listeners are off afterwards", await text("output"), "0");
  equal("later calls work", await call("poke", "?"), { result: null });
  equal("and see the page", await text("#host"), "host!?");

  // Calls made while another call waits for the DOM.
  await open("stops", "wasm");
  await inPage(() => {
    customElements.define("x-probe", class extends HTMLElement {
      connectedCallback() { window.test.program.poke("[in] "); }
      disconnectedCallback() { window.test.program.poke("[out] "); }
    });
  });
  await call("main");
  equal("a call that overlaps", await call("probe"), { result: null });
  equal("in the order JS gives", await text("#host"), "before [in] between [out] after");
  equal("nothing reported", await seen(), { reports: [], errors: [] });
  await click("count");
  equal("the page still works", await text("output"), "1");

  // An overlapping call that is cut off.
  await open("stops", "wasm");
  await inPage(() => {
    customElements.define("x-probe", class extends HTMLElement {
      connectedCallback() { window.test.program.overflow(); }
    });
  });
  await call("main");
  await call("probe");
  ({ reports, errors } = await seen());
  equal("the inner overflow is noticed", reports.some((r) => r.startsWith("tsrs stopped")), true);
  await click("count");
  equal("listeners are off after it", await text("output"), "0");
  equal("calls go on working", await call("poke", "."), { result: null });

  // Errors from the DOM are stops with a line.
  for (const [fn, marker, reason] of [["badTag", "tag", /createElement/], ["cycle", "cycle", /appendChild/]]) {
    await open("stops", "wasm");
    await call("main");
    const outcome = await call(fn);
    equal(`${fn} fails`, "error" in outcome, true);
    const report = (await seen()).reports[0] ?? "";
    equal(`${fn} reports its line`, report.startsWith(at(marker)) && reason.test(report), report ? true : report);
    await click("count");
    equal(`${fn} turns listeners off`, await text("output"), "0");
    equal(`${fn}: the next call works`, await call("poke", "."), { result: null });
  }

  // Many stops in a row must not wear the module out.
  await open("stops", "wasm");
  for (let i = 0; i < 500; i++) await call("badTag");
  await call("main");
  await click("count");
  equal("after 500 stops", await text("output"), "1");
}

// ----- The generated pages -----

async function pageTests() {
  const ready = (name) =>
    chrome.open(`/build/${name}/index.html`, "() => !!document.querySelector('#app button')");
  const banner = () =>
    inPage(() => {
      const box = document.getElementById("stopped");
      return { hidden: box.hidden, text: box.querySelector("p").textContent };
    });

  // `main` has run by itself.
  await ready("counter");
  await click("+");
  // The last "+" belongs to the counter that steps by ten.
  equal("the counter page counts", await text("#app p:nth-of-type(2) strong"), "10");
  equal("no banner", (await banner()).hidden, true);

  await ready("stops");
  await click("stop");
  equal("the banner", await banner(), { hidden: false, text: `${at("index")}index 3 is out of range for length 0` });
  await inPage(() => (window.old = true));
  await inPage(() => document.querySelector("#stopped button").click());
  await chrome.until("() => !window.old && !!document.querySelector('#app button')", "the page to start again");
  equal("the banner is gone", (await banner()).hidden, true);
  await click("count");
  equal("and the page works", await text("output"), "1");
}

try {
  for (const name of Object.keys(scripts)) {
    const js = await trace(name, "js");
    const wasm = await trace(name, "wasm");
    equal(`${name}: JS reports nothing`, [js.reports, js.errors], [[], []]);
    equal(`${name}: Wasm reports nothing`, [wasm.reports, wasm.errors], [[], []]);
    for (let i = 0; i < js.steps.length; i++) {
      equal(`${name}, step ${i + 1} (${js.steps[i].step})`, wasm.steps[i], js.steps[i]);
      // A missing button would make the comparison say nothing.
      if (js.steps[i].step.startsWith("click")) equal(`${name}: step ${i + 1} found its button`, js.steps[i].outcome, true);
    }
  }
  await stopTests();
  await pageTests();
} finally {
  chrome.close();
}

if (failures.length > 0) {
  console.log(failures.slice(0, 12).join("\n"));
  console.log(`${failures.length} of ${checks} browser checks failed`);
  process.exit(1);
}
console.log(`${checks} browser checks passed`);
process.exit(0);
