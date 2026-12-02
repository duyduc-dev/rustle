// Rows that come and go: a listener that holds an element of its own part of the
// page must not keep that part alive after it is removed.

import { equal } from "./checks.mjs";

/** `chrome` is the browser, `page` is the steps and `open`. */
export async function rowTests(chrome, { open, call, inPage }) {
  await open("rows", "wasm");
  // What Chrome keeps, after it has freed what it can.
  const nodes = async () => {
    await chrome.send("HeapProfiler.collectGarbage");
    await chrome.send("HeapProfiler.collectGarbage");
    return (await chrome.send("Memory.getDOMCounters")).result.nodes;
  };
  const modes = [
    [0, "the row itself"],
    [1, "only the row's id"],
    [2, "nothing"],
    [3, "another element of the row"],
    [4, "an input that reads its own value"],
    [6, "an object with a WeakRef to the row"],
  ];
  for (const [mode, what] of modes) {
    const before = await nodes();
    await inPage((mode) => {
      for (let round = 0; round < 5; round++) {
        window.test.program.addRows(mode, 400);
        window.test.program.clearRows();
      }
    }, mode);
    equal(`a listener that holds ${what} keeps no nodes`, (await nodes()) - before, 0);
  }

  // An element that only the listener holds must stay as long as the listener can run.
  await call("clearRows");
  await call("addRows", 5, 1);
  await chrome.send("HeapProfiler.collectGarbage");
  await chrome.send("HeapProfiler.collectGarbage");
  const note = await inPage(() => {
    const button = document.querySelector("li button");
    button.click();
    button.click();
    return document.querySelector("li").getAttribute("data-note");
  });
  equal("an element that only a listener holds is still there", note, "xx");

  // A `WeakRef` held in an object finds the row while the page has it.
  await call("clearRows");
  await call("addRows", 6, 1);
  const held = await inPage(() => {
    document.querySelector("li button").click();
    return document.querySelector("li").getAttribute("data-held");
  });
  equal("a WeakRef in an object finds the row", held, "yes");

  // The listeners still work: where they were added, and after the row is moved.
  await call("clearRows");
  await call("addRows", 3, 2);
  const results = await inPage(() => {
    const rows = [...document.querySelectorAll("li")];
    rows[0].querySelector("button").click();
    // Moved out of the page and back: a listener goes with its element.
    const second = rows[1];
    second.remove();
    document.getElementById("app").appendChild(second);
    second.querySelector("button").click();
    return rows.map((row) => [row.querySelector("span")?.textContent, row.getAttribute("data-clicked")]);
  });
  equal("a listener of a row works", results, [["gone", "yes"], ["gone", "yes"]]);
}
