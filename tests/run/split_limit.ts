// `split(separator, limit)` and the locale forms of the case methods.

export function limited(text: string, limit: number): string {
  return text.split(",", limit).join("|") + "#" + text.split(",", limit).length;
}

export function emptySeparator(text: string, limit: number): number {
  return text.split("", limit).length;
}

export function cases(text: string): string {
  return text.toLocaleUpperCase() + text.toLocaleLowerCase();
}
