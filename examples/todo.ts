// A to-do list: type a task and press Enter, tick it off, delete it.
//
// A listener that holds an element of its own row would keep the row in memory
// after it is deleted. So each row has an id, and its listeners look it up.

class TodoList {
  private open: i32 = 0;
  private made: i32 = 0;
  private rows: HTMLElement;
  private summary: HTMLElement;

  constructor(rows: HTMLElement, summary: HTMLElement) {
    this.rows = rows;
    this.summary = summary;
    this.show();
  }

  add(text: string): void {
    if (text === "") {
      return;
    }
    this.made++;
    this.open++;
    const id: string = `task-${this.made}`;

    const row: HTMLElement = element("li", "", this.rows);
    row.id = id;
    const box: HTMLInputElement = document.createElement("input");
    box.setAttribute("type", "checkbox");
    row.appendChild(box);
    element("span", text, row);
    const remove: HTMLElement = element("button", "delete", row);

    box.addEventListener("change", (): void => {
      this.toggle(id);
    });
    remove.addEventListener("click", (): void => {
      this.discard(id);
    });
    this.show();
  }

  toggle(id: string): void {
    const row: HTMLElement | null = document.getElementById(id);
    if (row !== null) {
      if (row.className === "done") {
        row.className = "";
        this.open++;
      } else {
        row.className = "done";
        this.open--;
      }
      this.show();
    }
  }

  discard(id: string): void {
    const row: HTMLElement | null = document.getElementById(id);
    if (row !== null) {
      if (row.className !== "done") {
        this.open--;
      }
      row.remove();
      this.show();
    }
  }

  private show(): void {
    this.summary.textContent = `${this.open} left to do`;
  }
}

function element(tag: string, text: string, parent: HTMLElement): HTMLElement {
  const created: HTMLElement = document.createElement(tag);
  created.textContent = text;
  parent.appendChild(created);
  return created;
}

// The Add button works only when something has been typed.
function allow(button: HTMLElement, input: HTMLInputElement): void {
  if (input.value === "") {
    button.setAttribute("disabled", "");
  } else {
    button.removeAttribute("disabled");
  }
}

export function main(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  element("style", ".done span { text-decoration: line-through; }", app);
  const input: HTMLInputElement = document.createElement("input");
  input.setAttribute("placeholder", "What needs doing?");
  app.appendChild(input);
  const button: HTMLElement = element("button", "Add", app);
  const rows: HTMLElement = element("ul", "", app);
  const list: TodoList = new TodoList(rows, element("p", "", app));
  allow(button, input);

  input.addEventListener("input", (): void => {
    allow(button, input);
  });
  input.addEventListener("keydown", (event: KeyboardEvent): void => {
    if (event.key === "Enter") {
      list.add(input.value);
      input.value = "";
      allow(button, input);
    }
  });
  button.addEventListener("click", (): void => {
    list.add(input.value);
    input.value = "";
    allow(button, input);
  });
}
