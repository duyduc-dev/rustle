// A counter component, built with the real DOM.

// What the counters share.
class Total {
  private clicks: i32 = 0;
  private label: HTMLElement;

  constructor(label: HTMLElement) {
    this.label = label;
    this.show();
  }

  add(): void {
    this.clicks++;
    this.show();
  }

  show(): void {
    this.label.textContent = `Clicks in total: ${this.clicks}`;
  }
}

class Counter {
  private count: i32 = 0;
  private step: i32;
  private output: HTMLElement;
  private total: Total;

  constructor(step: i32, output: HTMLElement, total: Total) {
    this.step = step;
    this.output = output;
    this.total = total;
  }

  change(direction: i32): void {
    this.count += direction * this.step;
    this.total.add();
    this.show();
  }

  reset(): void {
    this.count = 0;
    this.show();
  }

  show(): void {
    this.output.textContent = `${this.count}`;
  }
}

function element(tag: string, text: string, parent: HTMLElement): HTMLElement {
  const created: HTMLElement = document.createElement(tag);
  created.textContent = text;
  parent.appendChild(created);
  return created;
}

function addCounter(title: string, step: i32, total: Total, parent: HTMLElement): void {
  const box: HTMLElement = element("p", `${title}: `, parent);
  const output: HTMLElement = element("strong", "", box);
  const counter: Counter = new Counter(step, output, total);
  counter.show();

  element("button", "-", box).addEventListener("click", (): void => {
    counter.change(-1);
  });
  element("button", "+", box).addEventListener("click", (): void => {
    counter.change(1);
  });
  element("button", "reset", box).addEventListener("click", (): void => {
    counter.reset();
  });
}

export function main(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const label: HTMLElement = document.createElement("p");
  const total: Total = new Total(label);
  addCounter("Ones", 1, total, app);
  addCounter("Tens", 10, total, app);
  app.appendChild(label);
}
