// Objects that refer to each other in a cycle are freed, and what is in use is not.

interface Tree {
  depth: i32;
  parent: Tree | null;
  children: Tree[];
}

let kept: Tree | null = null;
let hook: () => i32 = (): i32 => 0;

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

// How far up the parent links go from the first leaf.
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

// A tree that stays: held by a top-level variable.
export function keep(depth: i32): i32 {
  kept = build(null, depth);
  return count(kept);
}

// Trees that are built and dropped: cycles nobody holds.
export function churn(rounds: i32, depth: i32): i32 {
  let total: i32 = 0;
  for (let r = 0; r < rounds; r++) {
    total += build(null, depth).children.length;
  }
  return total;
}

export function keptCount(): i32 {
  const tree = kept;
  return tree === null ? 0 : count(tree);
}

export function keptClimb(): i32 {
  const tree = kept;
  return tree === null ? -1 : climb(tree);
}

// A tree that only a function value holds.
export function holdTree(depth: i32): i32 {
  const tree = build(null, depth);
  hook = (): i32 => count(tree) * 1000 + climb(tree);
  return count(tree);
}

export function callHook(): i32 {
  return hook();
}
