// Collects what the checks find.

export const failures = [];
export let checks = 0;

export function equal(what, actual, expected) {
  checks++;
  const [a, e] = [JSON.stringify(actual), JSON.stringify(expected)];
  if (a === e) return;
  // Show where two long texts start to differ.
  let at = 0;
  while (a[at] === e[at]) at++;
  const from = Math.max(0, at - 60);
  failures.push(`${what}\n  expected ${e.slice(from, at + 120)}\n  actual   ${a.slice(from, at + 120)}`);
}
