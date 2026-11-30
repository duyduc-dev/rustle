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

export function badTag(): void {
  document.createElement("not a tag"); // stop: tag
}

export function cycle(): void {
  const outer: HTMLElement = document.createElement("div");
  const inner: HTMLElement = make("div", "", outer);
  inner.appendChild(outer); // stop: cycle
}
