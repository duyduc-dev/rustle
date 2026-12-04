// `for (const i in array)` gives the indexes as text, as in JS.

export function indexes(n: number): string {
  const items: number[] = [];
  for (let i = 0; i < n; i++) {
    items.push(i * i);
  }
  let out = "";
  for (const key in items) {
    out += key + ":" + items[Number(key)] + ";";
  }
  return out;
}

export function lettersIn(text: string): number {
  const letters = text.split("");
  let total = 0;
  for (const i in letters) {
    total += Number(i) * letters[Number(i)].length;
  }
  return total;
}

export function skipping(n: number): string {
  const items: string[] = [];
  for (let i = 0; i < n; i++) {
    items.push("x");
  }
  let out = "";
  for (const k in items) {
    if (k === "1") continue;
    if (k === "4") break;
    out += k;
  }
  return out;
}
