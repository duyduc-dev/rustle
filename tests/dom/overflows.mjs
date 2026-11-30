// Calls that are cut off by too many nested calls.

import { equal } from "./checks.mjs";

/** `page` is the steps and `open`. */
export async function overflowTests(page) {
  await overflowInListener(page);
  await overflowInExport(page);
  await overlappingCallCutOff(page);
}

async function overflowInListener({ open, call, click, text, seen }) {
  let reports, errors;
  // Too many nested calls inside a listener.
  await open("stops", "wasm");
  await call("main");
  await click("overflow");
  ({ reports, errors } = await seen());
  equal("one report for an overflow", reports.length, 1);
  equal("what it says", /^tsrs stopped.*(did not finish|too deep)/.test(reports[0]), true);
  await click("count");
  equal("listeners are off after an overflow", await text("output"), "0");
}

async function overflowInExport({ open, call, click, text, seen }) {
  let reports;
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
}

async function overlappingCallCutOff({ open, inPage, call, click, text, seen }) {
  let reports, errors;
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
}
