// Cycles that go through a Map, a Record and a Set: the same trees as cycles.ts.

interface Group {
  depth: i32;
  parent: Group | null;
  children: Map<string, Group>;
  byName: Record<string, Group>;
  friends: Set<Group>;
}

let kept: Group | null = null;
let hook: () => i32 = (): i32 => 0;

function build(parent: Group | null, depth: i32): Group {
  const node: Group = { depth, parent, children: new Map<string, Group>(), byName: {}, friends: new Set<Group>() };
  if (depth > 0) {
    for (let i = 0; i < 3; i++) {
      const child: Group = build(node, depth - 1);
      node.children.set(`${i}`, child);
      node.byName[`child${i}`] = child;
      node.friends.add(child);
    }
  }
  return node;
}

function count(node: Group): i32 {
  let total: i32 = 1;
  for (const child of node.children.values()) {
    total += count(child);
  }
  return total;
}

function climb(node: Group): i32 {
  let steps: i32 = 0;
  let at: Group = node;
  let next: Group | undefined = at.children.get("0");
  while (next !== undefined) {
    at = next;
    next = at.children.get("0");
  }
  let up: Group | null = at.parent;
  while (up !== null) {
    steps++;
    up = up.parent;
  }
  return steps;
}

export function keep(depth: i32): i32 {
  kept = build(null, depth);
  return count(kept);
}

export function churn(rounds: i32, depth: i32): i32 {
  let total: i32 = 0;
  for (let r = 0; r < rounds; r++) {
    total += build(null, depth).children.size;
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

export function holdTree(depth: i32): i32 {
  const tree = build(null, depth);
  hook = (): i32 => count(tree) * 1000 + climb(tree);
  return count(tree);
}

export function callHook(): i32 {
  return hook();
}
