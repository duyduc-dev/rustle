// A stop gives the program a fresh instance, so its top-level variables start
// again. The report says so.

let counter: i32 = 0;
let history: i32[] = [];

export function bump(): i32 {
  counter += 1;
  history.push(counter);
  return counter;
}

export function past(items: i32[], at: i32): i32 {
  counter += 100;
  return items[at]; // stop: past
}

export function show(): string {
  return counter + "/" + history.length;
}
