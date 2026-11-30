// The pages that `tsrs build` generates, loaded and used.

import { equal } from "./checks.mjs";
import { at } from "./setup.mjs";

export async function pageTests(chrome, steps) {
  const { inPage, click, type, press, text } = steps;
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

  await chrome.open("/build/todo/index.html", "() => !!document.querySelector('#app ul')");
  await type("#app > input", "write tests");
  await press("#app > input", "Enter");
  equal("the to-do page adds a task", await text("#app li span"), "write tests");
  equal("and counts it", await text("#app p"), "1 left to do");
}
