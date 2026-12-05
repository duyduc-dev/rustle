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

function attributes(box: HTMLElement, log: Log): void {
  const e: HTMLElement = make("div", "x", box);
  log.line(`[${e.className}] [${e.id}] ${e.getAttribute("title") === null}`);
  e.className = "one";
  e.className += " two";
  e.id = "made";
  e.id += 2;
  e.setAttribute("title", "t");
  log.line(`${e.className} ${e.id} ${e.getAttribute("title") ?? "none"}`);
  log.line(e.getAttribute("class") ?? "none");
  log.line(`${document.getElementById("made2") === e}`);
  e.id = "";
  log.line(`${document.getElementById("made2") === null} [${e.getAttribute("id") ?? "none"}]`);
  e.removeAttribute("title");
  e.removeAttribute("never");
  const title: string | null = e.getAttribute("title");
  log.line(`${title === null}`);
  e.setAttribute("data-odd", "\ud800 \"<>&\n 😀");
  const odd: string = e.getAttribute("data-odd") ?? "";
  log.line(`${odd.length} ${odd}`);
  e.setAttribute("UPPER", "case");
  log.line(e.getAttribute("upper") ?? "none");
  // Attributes do not disturb text that is still waiting.
  e.textContent = "later";
  e.className = "three";
  log.line(`${e.textContent} ${e.className}`);
}

function markup(box: HTMLElement, log: Log): void {
  const list: HTMLElement = make("ul", "", box);
  log.line(`[${list.innerHTML}]`);
  list.innerHTML = "<li>a</li><li class='x'>b &amp; c</li>";
  log.line(list.innerHTML);
  let items = 0;
  for (const _li of list.querySelectorAll("li")) items++;
  log.line(`${items} ${list.textContent}`);
  // Text that is waiting is seen by the read, and a write replaces what was there.
  list.textContent = "later";
  log.line(list.innerHTML);
  list.innerHTML = `<b>${list.textContent}</b>`;
  log.line(list.innerHTML);
  const item: HTMLElement = make("li", "kept", list);
  list.innerHTML = "";
  log.line(`[${list.innerHTML}] [${list.textContent}] ${item.parentElement === null}`);
  list.innerHTML += "<i>1</i>";
  list.innerHTML += "<i>2</i>";
  log.line(list.innerHTML);
  // A listener on an element that is replaced does not run again.
  const old: HTMLElement = make("button", "old", list);
  old.addEventListener("click", (): void => {
    log.line("old clicked");
  });
  list.innerHTML = "<button>new</button>";
  log.line(`${list.innerHTML}`);
}

function many(box: HTMLElement, log: Log): void {
  const list: HTMLElement = make("div", "", box);
  const a: HTMLElement = document.createElement("i");
  const b: HTMLElement = document.createElement("b");
  const c: HTMLElement = document.createElement("u");
  a.textContent = "a";
  b.textContent = "b";
  c.textContent = "c";
  list.append(a, b);
  log.line(list.innerHTML);
  list.prepend(c);
  log.line(list.innerHTML);
  list.prepend();
  list.append();
  // An element that is added again moves.
  list.append(c, a);
  log.line(list.innerHTML);
  list.replaceChildren(b, a);
  log.line(`${list.innerHTML} ${c.parentElement === null}`);
  list.replaceChildren();
  log.line(`[${list.innerHTML}] ${a.parentElement === null}`);
  // The body is the page's own.
  document.body.classList.add("seen");
  log.line(`${document.body.classList.contains("seen")} ${box.parentElement !== null}`);
  document.body.classList.remove("seen");
  const mark: HTMLElement = document.createElement("hr");
  document.body.append(mark);
  log.line(`${mark.parentElement === document.body}`);
  mark.remove();
}

function flags(box: HTMLElement, log: Log): void {
  const button = document.createElement("button") as HTMLButtonElement;
  button.textContent = "go";
  box.appendChild(button);
  log.line(`${button.disabled} ${button.hidden}`);
  button.disabled = true;
  button.hidden = true;
  log.line(`${button.disabled} ${button.hidden} ${button.getAttribute("disabled") !== null}`);
  button.addEventListener("click", (): void => {
    log.line("clicked");
  });
  button.disabled = false;
  button.hidden = !button.hidden;
  log.line(`${button.disabled} ${button.hidden}`);
  const form: HTMLFormElement = document.createElement("form");
  form.hidden = true;
  box.appendChild(form);
  log.line(`${form.hidden} ${form.getAttribute("hidden") !== null}`);
  const input: HTMLInputElement = document.createElement("input");
  input.disabled = true;
  log.line(`${input.disabled}`);
}

function siblings(box: HTMLElement, log: Log): void {
  const list: HTMLElement = make("ol", "", box);
  const mid: HTMLElement = make("li", "mid", list);
  const first: HTMLElement = document.createElement("li");
  first.textContent = "first";
  const last: HTMLElement = document.createElement("li");
  last.textContent = "last";
  mid.before(first);
  mid.after(last);
  log.line(list.innerHTML);
  const x: HTMLElement = document.createElement("b");
  const y: HTMLElement = document.createElement("i");
  x.textContent = "x";
  y.textContent = "y";
  mid.after(x, y);
  mid.before();
  log.line(list.innerHTML);
  // A copy of an element, with or without what is inside it.
  const deep = mid.cloneNode(true) as HTMLElement;
  const shallow = list.cloneNode(false) as HTMLElement;
  deep.textContent = `${deep.textContent}!`;
  log.line(`${deep.textContent} [${shallow.innerHTML}] ${deep.parentElement === null}`);
  const wrapper: HTMLElement = make("div", "", box);
  wrapper.className = "w";
  const inner: HTMLElement = make("span", "in", wrapper);
  inner.className = "i";
  const copy = wrapper.cloneNode(true) as HTMLElement;
  box.appendChild(copy);
  log.line(`${copy.innerHTML} ${copy.className} ${copy === wrapper}`);
  // A listener is not copied.
  let clicks = 0;
  inner.addEventListener("click", (): void => {
    clicks++;
  });
  log.line(`${clicks}`);
  // Moving: an element that is placed again moves.
  last.before(first);
  log.line(list.innerHTML);
  // With no parent, nothing happens.
  const lone: HTMLElement = document.createElement("p");
  lone.after(first);
  lone.before(last);
  log.line(`${first.parentElement === list}`);
}

function insertion(box: HTMLElement, log: Log): void {
  const host: HTMLElement = make("div", "", box);
  const core: HTMLElement = make("p", "core", host);
  core.insertAdjacentHTML("beforebegin", "<i>one</i>");
  core.insertAdjacentHTML("afterbegin", "<b>two</b>");
  core.insertAdjacentHTML("beforeend", "<b>three</b>");
  core.insertAdjacentHTML("afterend", "<u>four</u> text");
  log.line(host.innerHTML);
  core.textContent = "wiped";
  core.insertAdjacentHTML("beforeend", "<em>kept</em>");
  log.line(`${core.innerHTML} ${core.childElementCount}`);
  const where = "afterend";
  core.insertAdjacentHTML(where, "");
  log.line(`${host.childElementCount}`);
}

function storing(log: Log): void {
  localStorage.clear();
  log.line(`${localStorage.getItem("name")}`);
  localStorage.setItem("name", "ann");
  localStorage.setItem("count", `${1 + 1}`);
  const name: string | null = localStorage.getItem("name");
  log.line(`${name} ${localStorage.getItem("count")} ${localStorage.getItem("none") === null}`);
  localStorage.setItem("name", "bo");
  localStorage.removeItem("count");
  log.line(`${localStorage.getItem("name")} ${localStorage.getItem("count")}`);
  sessionStorage.setItem("s", "x");
  log.line(`${sessionStorage.getItem("s")} ${localStorage.getItem("s")}`);
  sessionStorage.clear();
  localStorage.clear();
  log.line(`${sessionStorage.getItem("s")} ${localStorage.getItem("name")}`);
}

function measuring(box: HTMLElement, log: Log): void {
  const block: HTMLElement = make("div", "", box);
  block.className = "measured";
  block.style.setProperty("width", "120px");
  block.style.setProperty("height", "30px");
  block.style.setProperty("padding", "5px");
  block.style.setProperty("overflow", "auto");
  log.line(`${block.offsetWidth} ${block.offsetHeight} ${block.clientWidth} ${block.clientHeight}`);
  const inner: HTMLElement = make("div", "", block);
  inner.style.setProperty("height", "100px");
  log.line(`${block.scrollHeight} ${block.scrollWidth} ${block.scrollTop} ${block.scrollLeft}`);
  log.line(`${inner.offsetTop} ${inner.offsetLeft} ${block.clientHeight < block.scrollHeight}`);
  // Text that is waiting to be written counts.
  const line: HTMLElement = make("p", "", box);
  line.style.setProperty("margin", "0");
  line.style.setProperty("font-size", "10px");
  line.style.setProperty("line-height", "10px");
  const empty: number = line.offsetHeight;
  line.textContent = "one";
  const full: number = line.offsetHeight;
  log.line(`${empty} ${full}`);
  // Not in the page: nothing to measure.
  const loose: HTMLElement = document.createElement("div");
  log.line(`${loose.offsetWidth} ${loose.clientHeight}`);
}

function scrolling(box: HTMLElement, log: Log): void {
  const pane: HTMLElement = make("div", "", box);
  pane.style.setProperty("height", "40px");
  pane.style.setProperty("width", "100px");
  pane.style.setProperty("overflow", "auto");
  const rows: HTMLElement[] = [];
  for (let i = 0; i < 10; i++) {
    const row: HTMLElement = make("div", `row ${i}`, pane);
    row.style.setProperty("height", "20px");
    rows.push(row);
  }
  log.line(`${pane.scrollTop}`);
  pane.scrollTop = 30;
  log.line(`${pane.scrollTop}`);
  pane.scrollTop = pane.scrollTop + 10;
  pane.scrollLeft = 5;
  log.line(`${pane.scrollTop} ${pane.scrollLeft}`);
  pane.scrollTop = 0;
  rows[9].scrollIntoView();
  log.line(`${pane.scrollTop > 0}`);
  rows[0].scrollIntoView();
  log.line(`${pane.scrollTop}`);
  pane.scrollTop = 100000;
  log.line(`${pane.scrollTop === pane.scrollHeight - pane.clientHeight}`);
  pane.scrollTop = 0;
  log.line(`${pane.scrollTop}`);
}

function rectangles(box: HTMLElement, log: Log): void {
  const block: HTMLElement = make("div", "", box);
  block.style.setProperty("width", "80px");
  block.style.setProperty("height", "20px");
  const r: DOMRect = block.getBoundingClientRect();
  log.line(`${r.width} ${r.height} ${r.right - r.left} ${r.bottom - r.top} ${r.x === r.left} ${r.y === r.top}`);
  block.style.setProperty("height", "50px");
  // A rectangle is a copy of the moment, not live.
  log.line(`${r.height} ${block.getBoundingClientRect().height}`);
  const wide: number = block.getBoundingClientRect().width;
  log.line(`${wide > 0}`);
  const loose: HTMLElement = document.createElement("div");
  const none = loose.getBoundingClientRect();
  log.line(`${none.width} ${none.top}`);
}

function navigation(box: HTMLElement, log: Log): void {
  const list: HTMLElement = make("ul", "", box);
  log.line(`${list.childElementCount} ${list.children.length} ${list.firstElementChild === null}`);
  const a: HTMLElement = make("li", "a", list);
  const b: HTMLElement = make("li", "b", list);
  const c: HTMLElement = make("li", "c", list);
  log.line(`${list.childElementCount} ${list.children.length}`);
  log.line(`${list.firstElementChild === a} ${list.lastElementChild === c}`);
  log.line(`${a.nextElementSibling === b} ${b.previousElementSibling === a}`);
  log.line(`${a.previousElementSibling === null} ${c.nextElementSibling === null}`);
  let text = "";
  for (const child of list.children) text += child.textContent;
  log.line(text);
  const names: string[] = Array.from(list.children).map((e) => e.textContent);
  log.line(names.join(","));
  list.appendChild(make("li", "d", box));
  log.line(`${list.children.length} ${list.childElementCount}`);
  // Text is not an element.
  const mixed: HTMLElement = make("p", "text ", box);
  const em: HTMLElement = make("em", "em", mixed);
  log.line(`${mixed.childElementCount} ${mixed.children[0] === em} ${mixed.firstElementChild === em}`);
  // Walking by siblings.
  let n = 0;
  for (let e = list.firstElementChild; e !== null; e = e.nextElementSibling) n++;
  log.line(`${n}`);
}

function removing(box: HTMLElement, log: Log): void {
  const parent: HTMLElement = make("div", "", box);
  const child: HTMLElement = make("span", "child", parent);
  child.textContent = "waiting";
  child.remove();
  log.line(`[${parent.textContent}] ${child.textContent}`);
  child.remove();
  parent.appendChild(child);
  log.line(parent.textContent);
  const named: HTMLElement = make("p", "named", box);
  named.id = "gone";
  named.remove();
  log.line(`${document.getElementById("gone") === null}`);
  parent.textContent = "pending";
  parent.remove();
  log.line(parent.textContent);
}

function describe(event: KeyboardEvent): string {
  return `<${event.key}>`;
}

function inputs(box: HTMLElement, log: Log): void {
  const input: HTMLInputElement = document.createElement("input");
  input.id = "typed";
  box.appendChild(input);
  log.line(`[${input.value}] ${input.checked}`);
  input.value = "a\ud800b";
  input.value += 1;
  log.line(`${input.value} ${input.value.length}`);
  // A text input drops line breaks.
  input.value = "line\nbreak";
  log.line(input.value);
  input.setAttribute("value", "default");
  log.line(input.value);

  const check: HTMLInputElement = document.createElement("input");
  check.setAttribute("type", "checkbox");
  check.id = "check";
  box.appendChild(check);
  check.checked = true;
  log.line(`${check.checked} ${check.value}`);
  check.checked = !check.checked;

  const seen: KeyboardEvent[] = [];
  input.addEventListener("input", (): void => {
    log.line(`input ${input.value}`);
  });
  input.addEventListener("change", (): void => {
    log.line(`change ${input.value}`);
  });
  input.addEventListener("keydown", (event: KeyboardEvent): void => {
    seen.push(event);
    const first: KeyboardEvent = seen[0];
    log.line(`${describe(event)} first ${first.key} of ${seen.length}: ${input.value}`);
  });
  input.addEventListener("keydown", (): void => {
    log.line("keydown, event ignored");
  });
  check.addEventListener("click", (): void => {
    log.line(`click ${check.checked}`);
  });
  check.addEventListener("input", (): void => {
    log.line(`input ${check.checked}`);
  });
  check.addEventListener("change", (): void => {
    log.line(`change ${check.checked}`);
  });
  // Elements other than inputs can listen too.
  box.addEventListener("keydown", (event: KeyboardEvent): void => {
    log.line(`box saw ${event.key}`);
  });
}

// A new input whose `change` listener writes to the page. Removing, wiping or
// moving it while it has the focus runs that listener in the middle of the call.
export function field(id: string): void {
  const app: HTMLElement = find("app");
  const holder: HTMLElement = make("div", "", app);
  holder.id = "holder-" + id;
  const input: HTMLInputElement = document.createElement("input");
  input.id = id;
  holder.appendChild(input);
  input.addEventListener("change", (): void => {
    const note: HTMLElement = find("host");
    note.textContent += `[${id} changed to ${input.value}]`;
  });
}

export function drop(id: string): string {
  const host: HTMLElement = find("host");
  host.textContent = "dropping ";
  find(id).remove();
  host.textContent += " dropped";
  return host.textContent;
}

export function wipe(id: string): string {
  const host: HTMLElement = find("host");
  host.textContent = "wiping ";
  find("holder-" + id).textContent = "wiped";
  host.textContent += " wiped";
  return host.textContent;
}

export function move(id: string): string {
  const host: HTMLElement = find("host");
  host.textContent = "moving ";
  find("app").appendChild(find(id));
  host.textContent += " moved";
  return host.textContent;
}

// What is printed holds every earlier write.
function printing(box: HTMLElement): void {
  const shown: HTMLElement = make("p", "", box);
  shown.textContent = "written just before printing";
  const missing: HTMLElement | null = document.getElementById("nowhere");
  console.log("element", shown, missing);
  const input: HTMLInputElement = document.createElement("input");
  input.id = "printed";
  box.appendChild(input);
  const rows: HTMLElement[] = [shown, input];
  console.log(rows.length, input);
  // Elements are found by identity, however they were reached.
  const again: HTMLElement | null = document.getElementById("printed");
  const inputs: HTMLInputElement[] = [input];
  if (again !== null) {
    console.log(rows.indexOf(again), rows.includes(shown, 1), inputs.includes(input));
  }
  const bigger: HTMLElement | null = rows.find((row: HTMLElement): boolean => row === input) ?? null;
  console.log(bigger, rows.slice().reverse());
  input.addEventListener("keydown", (event: KeyboardEvent): void => {
    shown.textContent = event.key;
    console.log(event, shown);
  });
}

// Finding elements by selector, and changing their classes and styles.
function styling(box: HTMLElement): void {
  box.id = "styled";
  const first: HTMLElement = make("p", "one", box);
  first.className = "item first";
  const second: HTMLElement = make("p", "two", box);
  second.classList.add("item", "second", "item");
  const found: HTMLElement | null = document.querySelector("#styled .item");
  const within: HTMLElement | null = box.querySelector(".second");
  const missing: HTMLElement | null = box.querySelector(".none");
  console.log(found === first, within === second, missing, document.querySelector("#styled p + p") === second);
  second.classList.remove("second", "absent");
  const on: boolean = first.classList.toggle("chosen");
  const off: boolean = first.classList.toggle("first");
  const forced: boolean = first.classList.toggle("forced", on);
  const kept: boolean = first.classList.toggle("chosen", true);
  console.log(on, off, forced, kept, first.classList.contains("item"), first.classList.contains("first"));
  first.style.color = "red";
  first.style.backgroundColor = "rgb(1, 2, 3)";
  first.style.width = "not a width";
  first.style.marginTop = "4px";
  second.style.setProperty("border-left", "2px solid blue");
  second.style.setProperty("--own", "yes");
  second.style.setProperty("color", "green");
  second.style.removeProperty("color");
  const color: string = first.style.color;
  console.log(color, first.style.width, second.style.getPropertyValue("--own"), second.style.getPropertyValue("color"));
  const input: HTMLInputElement = document.createElement("input");
  input.className = "field";
  box.appendChild(input);
  const byTag: HTMLInputElement | null = box.querySelector("input");
  const byClass: HTMLInputElement | null = document.querySelector("#styled .field");
  if (byTag !== null && byClass !== null) {
    byTag.value = "typed here";
    console.log(byClass.value, byTag === byClass);
  }
  // A query sees every earlier write: this text removes the elements inside.
  const holder: HTMLElement = make("div", "", box);
  make("b", "inside", holder);
  holder.textContent = "replaced";
  console.log(holder.querySelector("b"));
  const toggler: HTMLElement = make("button", "toggle", box);
  toggler.addEventListener("click", (): void => {
    toggler.classList.toggle("pressed");
    toggler.style.fontWeight = toggler.classList.contains("pressed") ? "bold" : "";
  });
}

// Finding every element that a selector names.
function listing(box: HTMLElement): void {
  box.id = "listed";
  const list: HTMLElement = make("ul", "", box);
  for (const word of ["a", "b", "c"]) {
    make("li", word, list).className = "entry";
  }
  const all: HTMLElement[] = Array.from(document.querySelectorAll<HTMLElement>("#listed .entry"));
  const within: HTMLElement[] = Array.from(list.querySelectorAll<HTMLElement>("li + li"));
  console.log(all.length, within.map((item: HTMLElement): string => item.textContent).join(), all[1] === within[0]);
  console.log(Array.from(box.querySelectorAll(".none")).length, within);
  // What is found does not change as the page does.
  for (const item of document.querySelectorAll<HTMLElement>("#listed li")) {
    item.textContent = item.textContent + item.textContent;
    make("li", "new", list).className = "added";
  }
  const both: HTMLElement[] = [...list.querySelectorAll<HTMLElement>(".added"), ...all];
  console.log(both.length, both.map((item: HTMLElement): string => item.textContent).join("|"));
  make("input", "", box).className = "one";
  make("input", "", box).className = "two";
  const fields: HTMLInputElement[] = Array.from(box.querySelectorAll<HTMLInputElement>("input"));
  for (const field of fields) {
    field.value = field.className;
  }
  console.log(fields.flatMap((field: HTMLInputElement): string[] => [field.value]).join());
}

// Going from an element outwards.
function around(box: HTMLElement): void {
  box.id = "around";
  const list: HTMLElement = make("ul", "", box);
  list.className = "outer";
  const row: HTMLElement = make("li", "", list);
  const label: HTMLElement = make("span", "x", row);
  const parent: HTMLElement | null = label.parentElement;
  console.log(parent === row, label.parentElement?.parentElement === list, label.parentElement?.className ?? "-");
  const nearest: HTMLElement | null = label.closest("li, ul");
  const outer: HTMLElement | null = label.closest<HTMLElement>(".outer");
  console.log(nearest === row, outer === list, label.closest("span") === label, label.closest("table"));
  console.log(label.matches("span"), label.matches("#around li > span"), row.matches(".outer"));
  const input: HTMLInputElement = document.createElement("input");
  row.appendChild(input);
  const found: HTMLInputElement | null = input.closest("input");
  console.log(found === input, found?.parentElement === row);
  // A text written just before has already removed what was inside.
  row.textContent = "gone";
  console.log(label.parentElement, label.closest("ul"), input.matches("li input"));
  let detached: HTMLElement | null = document.createElement("b");
  detached = detached.parentElement;
  console.log(detached);
  let step: HTMLElement | null = row;
  const path: string[] = [];
  while (step !== null && !step.matches("#around")) {
    path.push(step.matches("li") ? "li" : "ul");
    step = step.parentElement;
  }
  const last: string | null = path.findLast((p: string): boolean => p === "li") ?? null;
  console.log(path.join(">"), last);
}

// The focus, the mouse and the keys held with others. Changing an element that
// has the focus runs its `blur` listener in the middle of the call.
function watching(box: HTMLElement): void {
  box.id = "watched";
  const log: HTMLElement = make("p", "", box);
  const first: HTMLInputElement = document.createElement("input");
  first.id = "first";
  box.appendChild(first);
  const second: HTMLInputElement = document.createElement("input");
  second.id = "second";
  box.appendChild(second);
  let count: i32 = 0;
  const note: (text: string) => void = (text: string): void => {
    count++;
    log.textContent += `${count}:${text} `;
  };
  first.addEventListener("focus", (): void => note("focus1"));
  first.addEventListener("blur", (): void => note("blur1"));
  second.addEventListener("focus", (): void => note("focus2"));
  second.addEventListener("blur", (): void => note("blur2"));
  box.addEventListener("dblclick", (): void => note("double"));
  box.addEventListener("mouseenter", (): void => note("enter"));
  box.addEventListener("mouseleave", (): void => note("leave"));
  first.addEventListener("keydown", (event: KeyboardEvent): void => {
    note(`down ${event.key} ${event.shiftKey} ${event.ctrlKey} ${event.altKey} ${event.metaKey} ${event.repeat}`);
  });
  first.addEventListener("keyup", (event: KeyboardEvent): void => {
    note(`up ${event.key} ${event.shiftKey}`);
  });
  first.addEventListener("keyup", (): void => note("released"));
  make("button", "focus them", box).addEventListener("click", (): void => {
    note("[");
    first.focus();
    second.focus();
    second.blur();
    second.blur();
    note("]");
  });
  make("button", "change them", box).addEventListener("click", (): void => {
    first.focus();
    log.className = "busy";
    first.setAttribute("title", "t");
    first.classList.add("c");
    first.style.color = "red";
    first.value = "typed";
    first.setAttribute("disabled", "");
    note("disabled");
    first.removeAttribute("disabled");
    second.focus();
    box.appendChild(second);
    note("moved");
    second.focus();
    second.remove();
    note("removed");
    const holder: HTMLElement = make("span", "", box);
    holder.appendChild(second);
    second.focus();
    holder.textContent = "emptied";
    note("emptied");
  });
}

// Timers, and a form that is sent without leaving the page.
function timing(box: HTMLElement): void {
  const log: HTMLElement = make("p", "", box);
  const start: HTMLElement = make("button", "start", box);
  start.className = "start";
  let pending: number = 0;
  let ticks: i32 = 0;
  const begin: () => void = (): void => {
    log.textContent += "[";
    let own: i32 = 0;
    let every: number = 0;
    every = window.setInterval((): void => {
      own++;
      ticks++;
      log.textContent += `tick ${own} `;
      if (own === 3) {
        window.clearInterval(every);
        log.textContent += "]";
      }
    }, 5);
    pending = window.setTimeout((): void => {
      log.textContent += `late after ${ticks} `;
    }, 1000);
    setTimeout((): void => {
      log.textContent += "soon ";
    });
    const cancelled: number = setTimeout((): void => {
      log.textContent += "never ";
    }, 1);
    window.clearTimeout(cancelled);
    log.textContent += "set ";
  };
  start.addEventListener("click", (): void => {
    begin();
  });
  const cancel: HTMLElement = make("button", "cancel", box);
  cancel.className = "cancel";
  cancel.addEventListener("click", (): void => {
    begin();
    clearTimeout(pending);
    log.textContent += "cancelled ";
  });

  const form: HTMLElement = make("form", "", box);
  const input: HTMLInputElement = document.createElement("input");
  form.appendChild(input);
  const send: HTMLElement = make("button", "send", form);
  send.className = "send";
  let sent: i32 = 0;
  form.addEventListener("submit", (event: SubmitEvent): void => {
    event.preventDefault();
    sent++;
    log.textContent += `sent ${sent}: ${input.value} `;
    input.value = "";
  });
  form.addEventListener("submit", (): void => {
    log.textContent += "(again) ";
  });
  // A key that is refused is not typed.
  input.addEventListener("keydown", (event: KeyboardEvent): void => {
    if (event.key === "q") {
      event.preventDefault();
      log.textContent += "no q ";
    }
  });
}

// Variables at the top of the file, given values when the page loads.
const kept: string[] = [];
let clicks: i32 = 0;
const board: HTMLElement = document.createElement("div");

function counting(box: HTMLElement): void {
  box.appendChild(board);
  const button: HTMLElement = make("button", "remember", box);
  button.className = "remember";
  button.addEventListener("click", (): void => {
    clicks++;
    kept.push(`click ${clicks}`);
    board.textContent = kept.join(", ");
  });
}

// `!` and `as`, which TypeScript only believes and tsrs looks at.
function asserting(box: HTMLElement, log: Log): void {
  const field: HTMLElement = document.createElement("input");
  field.setAttribute("id", "asserted");
  box.appendChild(field);
  const input = document.getElementById("asserted") as HTMLInputElement;
  input.value = "typed";
  const again = document.querySelector("#asserted")! as HTMLInputElement;
  const gone = document.getElementById("nothing") as HTMLInputElement | null;
  const found = box.querySelector("input")!;
  const shown = (field as HTMLInputElement).value;
  document.getElementById("asserted")!.setAttribute("name", "seen");
  log.line(`${input.value} ${again.value} ${gone === null} ${found.getAttribute("name") ?? "-"} ${shown}`);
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
  attributes(app, log);
  markup(app, log);
  many(app, log);
  flags(app, log);
  siblings(app, log);
  navigation(app, log);
  insertion(app, log);
  storing(log);
  measuring(app, log);
  rectangles(app, log);
  scrolling(app, log);
  removing(app, log);
  inputs(make("section", "", app), log);
  printing(make("article", "", app));
  styling(make("aside", "", app));
  listing(make("header", "", app));
  around(make("main", "", app));
  watching(make("figure", "", app));
  timing(make("footer", "", app));
  counting(make("nav", "", app));
  asserting(make("address", "", app), log);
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
