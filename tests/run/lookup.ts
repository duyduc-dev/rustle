// `list[i]` where `undefined` is expected: past the end it is `undefined`, as in JS.

const words: string[] = ["a", "b", "c"];

function peek(list: number[], index: number): number | undefined {
  return list[index];
}

export function peeked(list: number[], index: number): number {
  const found = peek(list, index);
  return found === undefined ? -1 : found;
}

export function word(index: number): string {
  const found: string | undefined = words[index];
  return found ?? "none";
}

export function shape(index: number): string {
  let before: string | undefined = words[index - 1];
  let after: string | undefined = undefined;
  after = words[index + 1];
  return `${before ?? "-"}|${after ?? "-"}`;
}

export function inRange(index: number): boolean {
  const found: number | undefined = [10, 20][index];
  return found !== undefined;
}
