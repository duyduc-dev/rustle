// Delayed writes, and calls made while another call waits for the DOM.

import { equal } from "./checks.mjs";

/** `page` is the steps and `open`. */
export async function overlapTests(page) {
  await delayedWrites(page);
  await overlappingCalls(page);
  await writesSeenInOrder(page);
}

async function delayedWrites({ open, inPage }) {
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
}

async function overlappingCalls({ open, inPage, call, click, text, seen }) {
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
}

async function writesSeenInOrder({ open, inPage, call }) {
  // Every earlier write is on the page when code runs during an operation.
  await open("stops", "wasm");
  await inPage(() => {
    window.noted = [];
    const note = () => window.noted.push(document.getElementById("host").textContent);
    customElements.define("x-reader", class extends HTMLElement {
      static observedAttributes = ["data-x"];
      attributeChangedCallback() { note(); }
      disconnectedCallback() { note(); }
    });
  });
  await call("main");
  await call("observed");
  equal("writes are seen in order", await inPage(() => window.noted), ["first", "second", "third"]);
}
