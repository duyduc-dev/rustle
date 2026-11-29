// One function for numbers and strings.
function describe(value: number | string): string {
  if (typeof value === "number") {
    return `number ${value}`;
  }
  // Here `value` can only be a string.
  return `string of length ${value.length}`;
}

export function describeBoth(n: number, s: string): string {
  return `${describe(n)}, ${describe(s)}`;
}

// A mixed list.
export function total(n: i32): string {
  const items: (i32 | string | boolean)[] = [];
  for (let i: i32 = 0; i < n; i++) {
    if (i % 3 === 0) {
      items.push(i);
    } else if (i % 3 === 1) {
      items.push(`s${i}`);
    } else {
      items.push(i % 2 === 0);
    }
  }
  let sum: i32 = 0;
  let text: string = "";
  for (const item of items) {
    // For an `i32`, `typeof` also says "number".
    if (typeof item === "number") {
      sum += item;
    } else {
      text += `${item};`;
    }
  }
  return `${sum} ${text}`;
}

// With `null`.
function parseDigit(s: string): i32 | string | null {
  if (s === "") {
    return null;
  }
  if (s === "7") {
    return 7;
  }
  return s;
}

export function parsed(s: string): string {
  const result: i32 | string | null = parseDigit(s);
  if (result === null) {
    return "nothing";
  }
  if (typeof result === "string") {
    return "kept " + result;
  }
  return `digit ${result + 1}`;
}

// Assigning also narrows.
export function reassigned(n: number): number {
  let value: number | string = "start";
  let length: number = value.length;
  value = n;
  value += 1;
  length += value;
  return length;
}

// For the benchmark: a mixed list, read many times.
export function sumMixed(length: i32, rounds: i32): number {
  const items: (number | string)[] = [];
  for (let i: i32 = 0; i < length; i++) {
    if (i % 4 === 0) {
      items.push("abc");
    } else {
      items.push(i);
    }
  }
  let total: number = 0;
  for (let round: i32 = 0; round < rounds; round++) {
    for (const item of items) {
      if (typeof item === "number") {
        total += item;
      } else {
        total += item.length;
      }
    }
  }
  return total;
}
