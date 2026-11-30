// DOM work, timed in the browser by dom.mjs.

function host(): HTMLElement {
  return document.getElementById("host") ?? document.createElement("div");
}

// The same element over and over: only the last text can ever be seen.
export function sameElement(times: i32): void {
  const element: HTMLElement = host();
  for (let i: i32 = 0; i < times; i++) {
    element.textContent = `${i}`;
  }
}

// Two elements in turn, so every assignment reaches the page.
export function twoElements(times: i32): void {
  const element: HTMLElement = host();
  const first: HTMLElement = document.createElement("b");
  const second: HTMLElement = document.createElement("i");
  element.textContent = "";
  element.appendChild(first);
  element.appendChild(second);
  for (let i: i32 = 0; i < times; i += 2) {
    first.textContent = `${i}`;
    second.textContent = `${i}`;
  }
}

export function createRows(count: i32): void {
  const element: HTMLElement = host();
  element.textContent = "";
  for (let i: i32 = 0; i < count; i++) {
    const row: HTMLElement = document.createElement("p");
    row.textContent = `row ${i}`;
    element.appendChild(row);
  }
}

export function readText(times: i32): i32 {
  const element: HTMLElement = host();
  element.textContent = "a line of ordinary text";
  let total: i32 = 0;
  for (let i: i32 = 0; i < times; i++) {
    total += element.textContent.length;
  }
  return total;
}

// Mostly arithmetic, with the result written now and then.
export function computeAndShow(steps: i32): void {
  const element: HTMLElement = host();
  let sum: number = 0;
  for (let i: i32 = 1; i <= steps; i++) {
    const x: number = i;
    sum += 1 / (x * x);
    if (i % 1000000 === 0) {
      element.textContent = `${sum}`;
    }
  }
}

export function attributes(times: i32): i32 {
  const element: HTMLElement = host();
  let total: i32 = 0;
  for (let i: i32 = 0; i < times; i++) {
    element.setAttribute("data-n", "some value");
    total += (element.getAttribute("data-n") ?? "").length;
  }
  return total;
}

export function inputValue(times: i32): i32 {
  const input: HTMLInputElement = document.createElement("input");
  let total: i32 = 0;
  for (let i: i32 = 0; i < times; i++) {
    input.value = "what was typed";
    total += input.value.length;
  }
  return total;
}

export function addAndRemove(count: i32): void {
  const element: HTMLElement = host();
  element.textContent = "";
  for (let i: i32 = 0; i < count; i++) {
    const row: HTMLElement = document.createElement("p");
    row.className = "row";
    element.appendChild(row);
    row.remove();
  }
}

// One listener, clicked many times by the benchmark.
export function listen(): void {
  const button: HTMLElement = document.createElement("button");
  const label: HTMLElement = document.createElement("span");
  let count: i32 = 0;
  button.addEventListener("click", (): void => {
    count++;
    label.textContent = `${count}`;
  });
  const element: HTMLElement = host();
  element.textContent = "";
  element.appendChild(button);
  element.appendChild(label);
}
