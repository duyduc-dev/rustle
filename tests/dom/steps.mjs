// What the tests do to a page, and what they look at.

/** The steps, all run inside the page that `chrome` has open. */
export function stepsFor(chrome) {
  const { inPage } = chrome;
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
  // What inputs hold is not part of the HTML.
  const look = () =>
    inPage(() => [
      document.body.innerHTML.replace(/<script[^]*<\/script>/, ""),
      [...document.querySelectorAll("input")].map((input) => [input.value, input.checked]),
    ]);

  /** Gives an element the focus, with its text selected. */
  const focus = (selector) =>
    inPage((selector) => {
      const element = document.querySelector(selector);
      element?.focus();
      element?.select?.();
      return !!element;
    }, selector);

  // Typing and key presses go through the browser, as a person's would, so that
  // it fires the events it really fires.
  async function type(selector, text) {
    const found = await focus(selector);
    await chrome.send("Input.insertText", { text });
    return found;
  }

  async function press(selector, key) {
    const found = await focus(selector);
    const typed = key === "Enter" ? "\r" : key;
    const code = key === "Enter" ? 13 : key.toUpperCase().charCodeAt(0);
    const event = { key, windowsVirtualKeyCode: code };
    await chrome.send("Input.dispatchKeyEvent", { type: "keyDown", text: typed, ...event });
    await chrome.send("Input.dispatchKeyEvent", { type: "keyUp", ...event });
    return found;
  }

  /** A key pressed while others are held: Alt 1, Ctrl 2, Meta 4, Shift 8. */
  async function chord(selector, key, modifiers) {
    const found = await focus(selector);
    const event = { key, windowsVirtualKeyCode: key.toUpperCase().charCodeAt(0), modifiers: Number(modifiers) };
    await chrome.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...event });
    await chrome.send("Input.dispatchKeyEvent", { type: "keyUp", ...event });
    return found;
  }

  // An event that a person's mouse would cause.
  const mouse = (selector, type) =>
    inPage((selector, type) => {
      const element = document.querySelector(selector);
      element?.dispatchEvent(new MouseEvent(type, { bubbles: type === "dblclick" }));
      return !!element;
    }, selector, type);

  const tap = (selector) =>
    inPage((selector) => {
      const element = document.querySelector(selector);
      element?.click();
      return !!element;
    }, selector);
  const text = (selector) => inPage((selector) => document.querySelector(selector).textContent, selector);
  const seen = () => inPage(() => ({ reports: window.test.reports, errors: window.test.errors }));
  const printed = () => inPage(() => window.test.logged.splice(0));
  // Lets timers run.
  const wait = async (milliseconds) => {
    await new Promise((done) => setTimeout(done, Number(milliseconds)));
    return true;
  };

  // A click whose timers have all run by the time the page is looked at.
  const settle = async (selector, milliseconds) => (await tap(selector)) && wait(milliseconds);

  return { inPage, call, click, focus, type, press, chord, mouse, tap, look, text, seen, printed, wait, settle };
}
