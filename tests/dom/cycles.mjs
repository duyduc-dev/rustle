// Cycles in a page: what the listeners hold stays, and the garbage is freed.

import { equal } from "./checks.mjs";

/** `page` is the steps and `open`. */
export async function cycleTests({ open, call, click, text, inPage, seen }) {
  const clicks = async (name, times) => {
    for (let i = 0; i < times; i++) await click(name);
  };
  const memory = () => inPage(() => window.test.exports.memory.buffer.byteLength / 1048576);

  // The page shows the same in JS and in Wasm.
  const shown = {};
  for (const impl of ["js", "wasm"]) {
    await open("cycles", impl);
    await call("main");
    await clicks("churn", 30);
    await click("held");
    shown[impl] = [await text("output")];
    await click("churn");
    shown[impl].push(await text("output"));
  }
  equal("the held tree is whole after many collections", shown.wasm, shown.js);
  equal("what it shows", shown.wasm, ["40 3", "churned 9300"]);

  // Memory stops growing: 30 clicks make 363,000 cyclic objects.
  await open("cycles", "wasm");
  await call("main");
  await clicks("churn", 10);
  const start = await memory();
  await clicks("churn", 40);
  const growth = (await memory()) - start;
  equal(`memory is flat (grew ${growth.toFixed(1)} MB)`, growth <= 2, true);
  await click("held");
  equal("the tree that listeners hold is intact", await text("output"), "40 3");
  const { reports, errors } = await seen();
  equal("no report and no error", [reports.length, errors.length], [0, 0]);
}
