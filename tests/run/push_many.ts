// `push` and `unshift` with several values, with none, and with a spread.

interface Holder {
  list: i32[];
}

let seen: string = "";

function tell(value: i32): i32 {
  seen += `<${value}>`;
  return value;
}

export function several(n: i32): string {
  seen = "";
  const list: i32[] = [0];
  const a = list.push(tell(1), tell(n), tell(3));
  const b = list.unshift(tell(4), tell(5));
  const c = list.push();
  const d = list.unshift();
  list.push(list[0], list.length, list.pop()!);
  return `${list.join()} ${a} ${b} ${c} ${d} ${seen}`;
}

export function spread(n: i32): string {
  const first: i32[] = [];
  const more: i32[] = [];
  for (let i: i32 = 0; i < n; i++) more.push(i);
  const a = first.push(...more);
  const b = first.push(-1, ...more, -2, ...more);
  const c = first.unshift(...more, 100);
  // An array added to itself.
  const d = more.push(...more);
  const e = more.unshift(...more);
  // What was added is a copy of the items, not the array.
  if (more.length > 0) more[0] = 50;
  return `${first.join()} ${more.join()} ${a} ${b} ${c} ${d} ${e}`;
}

export function mixed(n: i32): string {
  const names: string[] = [];
  const set = new Set<string>();
  set.add("x").add(`y${n}`);
  names.push(...set, "z");
  names.unshift("a", ...set);
  const boxes: Holder[] = [{ list: [n] }];
  const other: Holder[] = [{ list: [1, 2] }];
  boxes.push(...other, other[0]);
  other[0].list.push(...boxes[0].list, n);
  const values: (number | string)[] = [];
  values.push(1.5, "two", names[0]);
  return `${names.join()} ${boxes.map((box) => box.list.join("+")).join()} ${values.length}`;
}
