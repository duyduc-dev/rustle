// Listeners that hold a cyclic tree while other clicks make cyclic garbage.

interface Tree {
  depth: i32;
  parent: Tree | null;
  children: Tree[];
}

function make(tag: string, text: string, parent: HTMLElement): HTMLElement {
  const created: HTMLElement = document.createElement(tag);
  created.textContent = text;
  parent.appendChild(created);
  return created;
}

function build(parent: Tree | null, depth: i32): Tree {
  const node: Tree = { depth, parent, children: [] };
  if (depth > 0) {
    for (let i = 0; i < 3; i++) {
      node.children.push(build(node, depth - 1));
    }
  }
  return node;
}

function count(node: Tree): i32 {
  let total: i32 = 1;
  for (const child of node.children) {
    total += count(child);
  }
  return total;
}

function climb(node: Tree): i32 {
  let steps: i32 = 0;
  let at: Tree = node;
  while (at.children.length > 0) {
    at = at.children[0];
  }
  let up: Tree | null = at.parent;
  while (up !== null) {
    steps++;
    up = up.parent;
  }
  return steps;
}

export function main(): void {
  const app: HTMLElement | null = document.getElementById("app");
  if (app === null) {
    return;
  }
  const label: HTMLElement = make("output", "start", app);
  // Only the listeners below hold this tree.
  const held: Tree = build(null, 3);
  let churned: i32 = 0;
  make("button", "churn", app).addEventListener("click", (): void => {
    // 100 trees of 121 nodes, which nothing holds afterwards.
    for (let i = 0; i < 100; i++) {
      churned += build(null, 4).children.length;
    }
    label.textContent = `churned ${churned}`;
  });
  make("button", "held", app).addEventListener("click", (): void => {
    label.textContent = `${count(held)} ${climb(held)}`;
  });
}
