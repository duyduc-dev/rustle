// Rows that come and go, with listeners that hold different things.

interface Holder {
  row: WeakRef<HTMLElement>;
}

function add(parent: HTMLElement, mode: i32, number: i32): void {
  const row: HTMLElement = document.createElement("li");
  const button: HTMLElement = document.createElement("button");
  button.textContent = "x";
  row.appendChild(button);
  parent.appendChild(row);
  if (mode === 0) {
    // Holds the row, which holds the button, which holds this listener.
    button.addEventListener("click", (): void => {
      row.textContent = "gone";
    });
  } else if (mode === 1) {
    // Holds only an id, and looks the row up.
    const id: string = `row-${number}`;
    row.id = id;
    button.addEventListener("click", (): void => {
      const found: HTMLElement | null = document.getElementById(id);
      if (found !== null) {
        found.textContent = "gone";
      }
    });
  } else if (mode === 3) {
    // Holds another element of the row.
    const label: HTMLElement = document.createElement("span");
    row.appendChild(label);
    button.addEventListener("click", (): void => {
      label.textContent = "gone";
      row.setAttribute("data-clicked", "yes");
    });
  } else if (mode === 4) {
    // An input that reads and writes its own value.
    const field: HTMLInputElement = document.createElement("input") as HTMLInputElement;
    row.appendChild(field);
    field.addEventListener("input", (): void => {
      field.value = field.value + "!";
    });
    button.addEventListener("click", (): void => {
      number++;
    });
  } else if (mode === 6) {
    // An object that points to the row weakly, which the listener holds: this
    // reaches the row through an object, which a closure cannot say weakly.
    const holder: Holder = { row: new WeakRef(row) };
    button.addEventListener("click", (): void => {
      const found: HTMLElement | undefined = holder.row.deref();
      if (found !== undefined) {
        found.setAttribute("data-held", "yes");
      }
    });
  } else if (mode === 5) {
    // An element that nothing but this listener holds: not in the page.
    const note: HTMLElement = document.createElement("span");
    button.addEventListener("click", (): void => {
      note.textContent = `${note.textContent}x`;
      row.setAttribute("data-note", note.textContent);
    });
  } else {
    button.addEventListener("click", (): void => {
      number++;
    });
  }
}

export function addRows(mode: i32, count: i32): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  for (let i: i32 = 0; i < count; i++) {
    add(app, mode, i);
  }
}

export function clearRows(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app !== null) {
    app.textContent = "";
  }
}
