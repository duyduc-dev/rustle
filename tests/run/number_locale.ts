// `n.toLocaleString()`: the host formats the number, as in JS.

export function plain(n: number): string {
  return n.toLocaleString();
}

export function english(n: number): string {
  return n.toLocaleString("en-US");
}

export function german(n: number): string {
  return n.toLocaleString("de-DE");
}

export function whole(n: i32): string {
  return `total: ${n.toLocaleString("en-US")}`;
}
