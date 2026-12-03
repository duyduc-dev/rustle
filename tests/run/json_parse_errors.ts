// What JSON.parse throws, and that it can be caught.

interface Point {
  x: number;
  y: number;
}

function parse(text: string): Point {
  return JSON.parse(text);
}

export function tryPoint(text: string): string {
  try {
    const p = parse(text);
    return "ok:" + p.x + "," + p.y;
  } catch (e) {
    return (e as Error).name;
  }
}

export function syntaxMessage(text: string): string {
  try {
    const p: Point = JSON.parse(text);
    return "ok" + p.x;
  } catch (e) {
    const error = e as Error;
    return error.name + ": " + error.message;
  }
}

export function afterwards(text: string): number {
  let count = 0;
  for (const part of [text, "{\"x\":1,\"y\":2}", text]) {
    try {
      const p: Point = JSON.parse(part);
      count += p.x + p.y;
    } catch (e) {
      count += 100;
    }
  }
  return count;
}
