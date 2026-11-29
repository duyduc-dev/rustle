// Linked list work, used by bench/bench.mjs.

interface Node {
  value: i32;
  next: Node | null;
}

// Building, walking and freeing a long list.
export function walkList(rounds: i32): number {
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    let head: Node | null = null;
    for (let i: i32 = 0; i < 100000; i++) {
      head = { value: i, next: head };
    }
    for (let node: Node | null = head; node !== null; node = node.next) {
      total += node.value;
    }
  }
  return total;
}
