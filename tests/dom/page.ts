// Everything the DOM support does. Run as plain JS and as Wasm: the page must
// look the same after every step.

class Log {
  private out: HTMLElement;

  constructor(out: HTMLElement) {
    this.out = out;
  }

  line(text: string): void {
    const row: HTMLElement = document.createElement("li");
    row.textContent = text;
    this.out.appendChild(row);
  }
}

interface Row {
  label: HTMLElement;
  hits: i32;
}

function make(tag: string, text: string, parent: HTMLElement): HTMLElement {
  const created: HTMLElement = document.createElement(tag);
  created.textContent = text;
  parent.appendChild(created);
  return created;
}

function find(id: string): HTMLElement {
  return document.getElementById(id) ?? document.createElement("template");
}

// A write that has not been used yet must still be seen by every read.
function reading(box: HTMLElement, log: Log): void {
  const parent: HTMLElement = make("div", "", box);
  const child: HTMLElement = make("span", "first", parent);
  child.textContent = "second";
  log.line(child.textContent);
  child.textContent = "third";
  log.line(parent.textContent);
  child.textContent = "a";
  child.textContent = "b";
  child.textContent += "c";
  child.textContent += 4;
  child.textContent += true;
  log.line(`${child.textContent} ${child.textContent.length}`);

  // Replacing the parent's text removes the child, which keeps its own.
  child.textContent = "kept";
  parent.textContent = "replaced";
  log.line(`${parent.textContent} ${child.textContent}`);
  parent.appendChild(child);
  log.line(parent.textContent);

  // Writing then appending keeps both.
  const tail: HTMLElement = document.createElement("em");
  tail.textContent = "tail";
  parent.textContent = "text ";
  parent.appendChild(tail);
  log.line(parent.textContent + "/" + tail.textContent);

  // Replacing an element's text removes elements that could be found by id.
  const outer: HTMLElement = find("outer");
  const before: boolean = document.getElementById("inner") !== null;
  outer.textContent = "emptied";
  log.line(`${before} ${document.getElementById("inner") === null}`);
}

// The same element reached through two handles.
function handles(log: Log): void {
  const a: HTMLElement = find("host");
  const b: HTMLElement = find("host");
  a.textContent = "1";
  b.textContent = "2";
  a.textContent += "3";
  log.line(`${a.textContent} ${b.textContent} ${a === b} ${a !== b}`);
  b.textContent = "4";
  a.textContent = "5";
  log.line(b.textContent);
  a.textContent = "6";
  b.textContent = "7";
}

function pick(items: HTMLElement[], calls: i32[]): HTMLElement {
  calls.push(1);
  return items[calls.length - 1];
}

function disturb(element: HTMLElement): string {
  element.textContent = "disturbed";
  return "+added";
}

// The element is found once, and read before the value is worked out.
function order(box: HTMLElement, log: Log): void {
  const items: HTMLElement[] = [make("b", "x", box), make("b", "y", box)];
  const calls: i32[] = [];
  pick(items, calls).textContent += "!";
  items[1].textContent += disturb(items[1]);
  log.line(`${items[0].textContent} ${items[1].textContent} ${calls.length}`);
  for (const item of items) {
    item.textContent += "?";
  }
  log.line(items.map((item: HTMLElement): string => item.textContent).reduce(
    (all: string, text: string): string => all + text + ";",
    "",
  ));
}

function moving(box: HTMLElement, log: Log): void {
  const left: HTMLElement = make("div", "", box);
  const right: HTMLElement = make("div", "", box);
  const item: HTMLElement = make("i", "moved", left);
  item.textContent = "moving";
  right.appendChild(item);
  log.line(`[${left.textContent}] [${right.textContent}]`);
}

function finding(log: Log): void {
  const missing: HTMLElement | null = document.getElementById("nowhere");
  const present: HTMLElement | null = document.getElementById("host");
  log.line(`${missing === null} ${present !== null} ${missing === present}`);
  if (present !== null) {
    log.line(`${present === find("host")} ${present === find("app")}`);
  }
  // Not every element is an HTML element.
  const drawing: HTMLElement = find("vector");
  drawing.textContent = "drawn";
  log.line(drawing.textContent);
}

function text(box: HTMLElement, log: Log): void {
  const odd: HTMLElement = make("p", "\ud800 😀 <b>&amp;</b> \n end \udc00", box);
  log.line(`${odd.textContent.length} ${odd.textContent}`);
  odd.textContent = "";
  log.line(`${odd.textContent.length}`);
}

function clicking(box: HTMLElement, log: Log): void {
  const rows: Row[] = [];
  const area: HTMLElement = make("div", "", box);
  for (let i: i32 = 0; i < 3; i++) {
    const row: Row = { label: make("span", "0", area), hits: 0 };
    rows.push(row);
    make("button", `row ${i}`, area).addEventListener("click", (): void => {
      row.hits += i + 1;
      row.label.textContent = `${row.hits}`;
      log.line(`row ${i}: ${row.hits} of ${rows.length}`);
    });
  }
  // A listener that adds listeners.
  let made: i32 = 0;
  make("button", "more", box).addEventListener("click", (): void => {
    made++;
    const own: i32 = made;
    make("button", `extra ${own}`, box).addEventListener("click", (): void => {
      log.line(`extra ${own} of ${made}`);
    });
  });
  // Two listeners on one element run in the order added.
  const twice: HTMLElement = make("button", "twice", box);
  twice.addEventListener("click", (): void => {
    log.line("first");
  });
  twice.addEventListener("click", (): void => {
    log.line("second");
  });
  // A listener that removes the button being clicked.
  const holder: HTMLElement = make("div", "", box);
  make("button", "remove", holder).addEventListener("click", (): void => {
    holder.textContent = "gone";
  });
}

export function main(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const log: Log = new Log(make("ul", "", app));
  reading(app, log);
  handles(log);
  order(app, log);
  moving(app, log);
  finding(log);
  text(app, log);
  clicking(app, log);
}

// Exports see what earlier calls wrote.
export function read(id: string): string {
  return find(id).textContent;
}

export function write(id: string, value: string, times: i32): void {
  const element: HTMLElement = find(id);
  for (let i: i32 = 0; i < times; i++) {
    element.textContent = value + i;
  }
}
