// A function that returns a function. `count` lives on after the call.
export function counter(times: i32): i32 {
  const next: () => i32 = makeCounter();
  let last: i32 = 0;
  for (let i: i32 = 0; i < times; i++) {
    last = next();
  }
  return last;
}

function makeCounter(): () => i32 {
  let count: i32 = 0;
  return (): i32 => {
    count++;
    return count;
  };
}

// Functions as values.
function double(x: number): number {
  return x * 2;
}

function applyTwice(f: (x: number) => number, value: number): number {
  return f(f(value));
}

export function composed(value: number, extra: number): number {
  const add: (x: number) => number = (x: number): number => x + extra;
  return applyTwice(double, value) + applyTwice(add, value);
}

// Array methods with arrow functions written in place.
export function sumOfEvenSquares(limit: i32): i32 {
  const numbers: i32[] = [];
  for (let i: i32 = 0; i < limit; i++) {
    numbers.push(i);
  }
  return numbers
    .filter((n: i32): boolean => n % 2 === 0)
    .map((n: i32): i32 => n * n)
    .reduce((total: i32, n: i32): i32 => total + n, 0);
}

export function report(limit: i32): string {
  const words: string[] = ["pear", "fig", "banana", "kiwi"];
  let text: string = "";
  words
    .filter((word: string): boolean => word.length <= limit)
    .forEach((word: string, index: i32): void => {
      text += `${index}:${word} `;
    });
  const long: i32 = words.findIndex((word: string): boolean => word.length > limit);
  return `${text}first long: ${long}`;
}

// Each round of a loop has its own variable, as `let` does in JavaScript.
export function captured(): i32 {
  const readers: (() => i32)[] = [];
  for (let i: i32 = 0; i < 3; i++) {
    readers.push((): i32 => i * 10);
  }
  return readers.reduce((total: i32, read: () => i32): i32 => total * 100 + read(), 0);
}

class Button {
  clicks: i32;
  handler: (() => void) | null;

  constructor() {
    this.clicks = 0;
    this.handler = null;
  }

  listen(): void {
    this.handler = (): void => {
      this.clicks++;
    };
  }

  press(): void {
    const handler: (() => void) | null = this.handler;
    if (handler !== null) {
      handler();
    }
  }
}

export function pressButton(times: i32): i32 {
  const button: Button = new Button();
  button.listen();
  for (let i: i32 = 0; i < times; i++) {
    button.press();
  }
  return button.clicks;
}
