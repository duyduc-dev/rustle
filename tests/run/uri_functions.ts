// `encodeURIComponent`, `decodeURIComponent`, `encodeURI` and `decodeURI`.

export function encoded(s: string): string {
  return encodeURIComponent(s);
}

export function decoded(s: string): string {
  return decodeURIComponent(s);
}

export function wholeUri(s: string): string {
  return decodeURI(encodeURI(s));
}

export function query(a: string, b: string): string {
  return `?a=${encodeURIComponent(a)}&b=${encodeURIComponent(b)}`;
}
