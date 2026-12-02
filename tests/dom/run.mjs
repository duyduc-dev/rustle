// Runs DOM programs in headless Chrome.
//
// - page.ts, examples/counter.ts and examples/todo.ts run as plain JS and as
//   Wasm. After every step both pages must look the same (compare.mjs).
// - stops.ts checks what a stop does to the page (stops.mjs, overflows.mjs,
//   overlaps.mjs).
// - The pages that `tsrs build` generates are loaded and used (generated.mjs).
//
// usage: node run.mjs <work dir>, after `tsrs build` of page.ts, stops.ts,
// counter.ts and todo.ts there.
// Set CHROME to the browser binary if it is not at the macOS default.

import { resolve } from "node:path";
import { checks, failures } from "./checks.mjs";
import { compareWithJs } from "./compare.mjs";
import { cycleTests } from "./cycles.mjs";
import { pageTests } from "./generated.mjs";
import { overflowTests } from "./overflows.mjs";
import { overlapTests } from "./overlaps.mjs";
import { rowTests } from "./rows.mjs";
import { setup } from "./setup.mjs";
import { stepsFor } from "./steps.mjs";
import { stopTests } from "./stops.mjs";

const { chrome, open } = await setup(resolve(process.argv[2]));
const steps = stepsFor(chrome);
try {
  await compareWithJs(open, steps);
  const page = { open, ...steps };
  await overlapTests(page);
  await stopTests(page);
  await overflowTests(page);
  await cycleTests(page);
  await rowTests(chrome, page);
  await pageTests(chrome, steps);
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
