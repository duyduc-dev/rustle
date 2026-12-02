// Numbers only, so no stack check: the engine's limit ends a deep call first.
function dive(depth: i32, value: i32): i32 {
  if (depth === 0) {
    return Math.abs(value);
  }
  return dive(depth - 1, value) + 1;
}

export function run(depth: i32, value: i32): i32 {
  return dive(depth, value);
}

// Another place to stop at, so that its report can be told from the first.
export function again(value: i32): i32 {
  return Math.abs(value); // stop: again
}
