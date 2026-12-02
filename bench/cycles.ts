// Trees whose nodes point back to their parent (a cycle), and the same trees
// without that pointer.
interface Cyclic {
  depth: i32;
  parent: Cyclic | null;
  children: Cyclic[];
}

interface Plain {
  depth: i32;
  children: Plain[];
}

function buildCyclic(parent: Cyclic | null, depth: i32): Cyclic {
  const node: Cyclic = { depth, parent, children: [] };
  if (depth > 0) {
    for (let i = 0; i < 3; i++) {
      node.children.push(buildCyclic(node, depth - 1));
    }
  }
  return node;
}

function buildPlain(depth: i32): Plain {
  const node: Plain = { depth, children: [] };
  if (depth > 0) {
    for (let i = 0; i < 3; i++) {
      node.children.push(buildPlain(depth - 1));
    }
  }
  return node;
}

function countCyclic(node: Cyclic): i32 {
  let total: i32 = 1;
  for (const child of node.children) {
    total += countCyclic(child);
  }
  return total;
}

function countPlain(node: Plain): i32 {
  let total: i32 = 1;
  for (const child of node.children) {
    total += countPlain(child);
  }
  return total;
}

// Builds and drops `rounds` trees of 3^(depth+1)/2 nodes.
export function churnCyclic(rounds: i32, depth: i32): i32 {
  let total: i32 = 0;
  for (let r = 0; r < rounds; r++) {
    total += buildCyclic(null, depth).children.length;
  }
  return total;
}

export function churnPlain(rounds: i32, depth: i32): i32 {
  let total: i32 = 0;
  for (let r = 0; r < rounds; r++) {
    total += buildPlain(depth).children.length;
  }
  return total;
}

// One big tree, built once and walked `walks` times: the cost of visiting
// every node, which a collector's marking would also pay.
export function walkBig(depth: i32, walks: i32): i32 {
  const root = buildPlain(depth);
  let total: i32 = 0;
  for (let w = 0; w < walks; w++) {
    total += countPlain(root);
  }
  return total;
}
