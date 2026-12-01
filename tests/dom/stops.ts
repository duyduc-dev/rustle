// What happens to a page when its program stops. Only the Wasm is run: plain JS
// carries on after an error.

function make(tag: string, text: string, parent: HTMLElement): HTMLElement {
  const created: HTMLElement = document.createElement(tag);
  created.textContent = text;
  parent.appendChild(created);
  return created;
}

function endless(label: HTMLElement, depth: i32): string {
  return endless(label, depth + 1) + label.textContent;
}

export function main(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const label: HTMLElement = make("output", "0", app);
  let count: i32 = 0;
  make("button", "count", app).addEventListener("click", (): void => {
    count++;
    label.textContent = `${count}`;
  });
  make("button", "stop", app).addEventListener("click", (): void => {
    label.textContent = "about to stop";
    const none: i32[] = [];
    label.textContent = `${none[3]}`; // stop: index
  });
  make("button", "overflow", app).addEventListener("click", (): void => {
    label.textContent = endless(label, 0);
  });
}

export function overflow(): string {
  return endless(document.createElement("p"), 0);
}

export function poke(text: string): void {
  const host: HTMLElement | null = document.getElementById("host");
  if (host !== null) {
    host.textContent += text;
  }
}

// The test gives `x-probe` elements code that calls `poke` or `overflow` while
// they are added to or removed from the page.
export function probe(): void {
  const app: HTMLElement | null = document.getElementById("app");
  const host: HTMLElement | null = document.getElementById("host");
  if (app === null || host === null) {
    return;
  }
  const box: HTMLElement = make("div", "", app);
  host.textContent = "before ";
  make("x-probe", "", box);
  host.textContent += "between ";
  box.textContent = "emptied";
  host.textContent += "after";
}

export function burst(times: i32): void {
  const host: HTMLElement | null = document.getElementById("host");
  if (host !== null) {
    for (let i: i32 = 0; i < times; i++) {
      host.textContent = `${i}`;
    }
  }
}

// An input whose `change` listener stops the program, and which can be removed
// while it has the focus.
export function watched(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const input: HTMLInputElement = document.createElement("input");
  input.id = "watched";
  app.appendChild(input);
  input.addEventListener("change", (): void => {
    const none: i32[] = [];
    input.value = `${none[1]}`; // stop: inner
  });
  input.addEventListener("keydown", (event: KeyboardEvent): void => {
    if (event.key === "s") {
      const none: i32[] = [];
      input.value = `${none[2]}`; // stop: key
    }
  });
}

export function unwatch(): string {
  const input: HTMLElement | null = document.getElementById("watched");
  if (input !== null) {
    input.remove();
  }
  return "removed";
}

// Code on the page that runs during an operation must see every earlier write.
// The test makes `x-reader` elements note what `host` holds when they change.
export function observed(): void {
  const app: HTMLElement | null = document.getElementById("app");
  const host: HTMLElement | null = document.getElementById("host");
  if (app === null || host === null) {
    return;
  }
  const reader: HTMLElement = make("x-reader", "", app);
  host.textContent = "first";
  reader.setAttribute("data-x", "1");
  host.textContent = "second";
  reader.removeAttribute("data-x");
  host.textContent = "third";
  reader.remove();
}

export function badName(): void {
  document.createElement("p").setAttribute("not a name", ""); // stop: name
}

export function badTag(): void {
  document.createElement("not a tag"); // stop: tag
}

// A stop in a timer ends the program's other timers too.
export function timed(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const label: HTMLElement = make("output", "", app);
  label.id = "timed";
  let ticks: i32 = 0;
  setInterval((): void => {
    ticks++;
    label.textContent = `tick ${ticks}`;
    if (ticks === 2) {
      const none: i32[] = [];
      label.textContent = `${none[4]}`; // stop: timer
    }
  }, 5);
  setTimeout((): void => {
    label.textContent = "must not run";
  }, 100);
}

// A stop replaces the instance, so variables at the top start again.
let visits: i32 = 0;

export function visit(): i32 {
  visits++;
  return visits;
}

export function badSelector(): void {
  const found: HTMLElement | null = document.querySelector("p..q"); // stop: selector
}

export function badClass(): void {
  document.createElement("p").classList.add("two words"); // stop: class
}

export function notInput(): void {
  const found: HTMLInputElement | null = document.querySelector("#app"); // stop: kind
}

export function missing(): void {
  document.getElementById("nowhere")!.remove(); // stop: missing
}

export function notAnInput(): void {
  const found = document.getElementById("app") as HTMLInputElement; // stop: as
}

export function badSelectorAll(): void {
  for (const found of document.querySelectorAll("p[")) { // stop: every
    found.remove();
  }
}

export function notInputs(): void {
  const found: HTMLInputElement[] = Array.from(document.querySelectorAll<HTMLInputElement>("#app")); // stop: kinds
}

export function badClosest(): void {
  const found: HTMLElement | null = document.createElement("p").closest("p["); // stop: around
}

export function badMatch(): void {
  document.createElement("p").matches(""); // stop: match
}

export function cycle(): void {
  const outer: HTMLElement = document.createElement("div");
  const inner: HTMLElement = make("div", "", outer);
  inner.appendChild(outer); // stop: cycle
}
