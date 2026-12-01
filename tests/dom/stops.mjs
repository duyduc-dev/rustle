// What a stop does to a page. Only the Wasm is run: plain JS carries on after
// an error.

import { equal } from "./checks.mjs";
import { at } from "./setup.mjs";

/** `page` is the steps and `open`. */
export async function stopTests(page) {
  await stopInListener(page);
  await stopInKeydown(page);
  await stopWhileInterrupting(page);
  await domErrors(page);
  await stopInTimer(page);
  await variablesStartAgain(page);
  await manyStops(page);
}

async function stopInListener({ open, inPage, call, click, text, seen }) {
  // A stop inside a listener.
  await open("stops", "wasm");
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
}

async function stopInKeydown({ open, call, click, press, text, seen }) {
  let reports;
  // Other events stop and switch off in the same way.
  await open("stops", "wasm");
  await call("main");
  await call("watched");
  await press("#watched", "s");
  ({ reports } = await seen());
  equal("a stop in a keydown listener", reports, [`${at("key")}index 2 is out of range for length 0`]);
  await click("count");
  equal("and listeners are off", await text("output"), "0");
}

async function stopWhileInterrupting({ open, call, click, type, text, seen }) {
  let reports;
  // A stop in a listener that runs in the middle of another call. That call goes
  // on, as it would in JS, and the page is switched off.
  await open("stops", "wasm");
  await call("main");
  await call("watched");
  await type("#watched", "x");
  equal("the interrupted call finishes", await call("unwatch"), { result: "removed" });
  ({ reports } = await seen());
  equal("the inner stop is reported", reports[0], `${at("inner")}index 1 is out of range for length 0`);
  await click("count");
  equal("listeners are off after it", await text("output"), "0");
  equal("calls go on working afterwards", await call("poke", "."), { result: null });
}

async function stopInTimer({ open, call, text, seen, wait }) {
  await open("stops", "wasm");
  await call("timed");
  await wait(250);
  const { reports, errors } = await seen();
  equal("a stop in a timer", reports, [`${at("timer")}index 4 is out of range for length 0`]);
  equal("it ran once", errors.length, 1);
  equal("no timer runs afterwards", await text("#timed"), "tick 2");
  equal("calls go on working", await call("poke", "."), { result: null });
}

async function variablesStartAgain({ open, call }) {
  await open("stops", "wasm");
  await call("visit");
  equal("a variable keeps its value", await call("visit"), { result: 2 });
  await call("badTag");
  equal("after a stop it starts again", await call("visit"), { result: 1 });
}

async function domErrors({ open, call, click, text, seen }) {
  // Errors from the DOM are stops with a line.
  for (const [fn, marker, reason] of [
    ["badTag", "tag", /createElement/],
    ["cycle", "cycle", /appendChild/],
    ["badName", "name", /setAttribute/],
    ["badSelector", "selector", /selector/],
    ["badClass", "class", /class name/],
    ["notInput", "kind", /not an <input>/],
    ["badSelectorAll", "every", /selector/],
    ["badClosest", "around", /selector/],
    ["badMatch", "match", /selector/],
    ["notInputs", "kinds", /not an <input>/],
    ["missing", "missing", /value is missing where `!` or `as`/],
    ["notAnInput", "as", /not an <input>/],
  ]) {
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
}

async function manyStops({ open, call, click, text }) {
  // Many stops in a row must not wear the module out.
  await open("stops", "wasm");
  for (let i = 0; i < 500; i++) await call("badTag");
  await call("main");
  await click("count");
  equal("after 500 stops", await text("output"), "1");
}
