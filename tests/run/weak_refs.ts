// `WeakRef<T>`: a back link that does not keep its target alive, so the trees
// need no cycle collector. The same trees as cycles.ts.

interface Tree {
  depth: i32;
  parent: WeakRef<Tree> | null;
  children: Tree[];
}

let kept: Tree | null = null;
let hook: () => i32 = (): i32 => 0;

function build(parent: Tree | null, depth: i32): Tree {
  const link: WeakRef<Tree> | null = parent === null ? null : new WeakRef(parent);
  const node: Tree = { depth, parent: link, children: [] };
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
  let up: WeakRef<Tree> | null = at.parent;
  while (up !== null) {
    const found: Tree | undefined = up.deref();
    if (found === undefined) {
      return -1;
    }
    steps++;
    up = found.parent;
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

export function holdTree(depth: i32): i32 {
  const tree = build(null, depth);
  hook = (): i32 => count(tree) * 1000 + climb(tree);
  return count(tree);
}

export function callHook(): i32 {
  return hook();
}

// A type whose only way back is a `WeakRef` is not recursive: nothing about it needs
// the cycle collector.
interface Leaf {
  value: i32;
  owner: WeakRef<Owner> | null;
}

interface Owner {
  leaves: Leaf[];
}

export function owners(n: i32): i32 {
  const owner: Owner = { leaves: [] };
  for (let i: i32 = 0; i < n; i++) {
    owner.leaves.push({ value: i, owner: new WeakRef(owner) });
  }
  let total: i32 = 0;
  for (const leaf of owner.leaves) {
    const link: WeakRef<Owner> | null = leaf.owner;
    if (link !== null) {
      const back: Owner | undefined = link.deref();
      if (back !== undefined) {
        total += leaf.value + back.leaves.length;
      }
    }
  }
  return total;
}

// A weak link to something the caller still holds, and to something that is gone.
export function gone(): i32 {
  let link: WeakRef<Tree> | null = null;
  {
    const short: Tree = { depth: 7, parent: null, children: [] };
    link = new WeakRef(short);
  }
  return 1;
}
