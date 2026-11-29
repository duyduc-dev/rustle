// String work, used by bench/bench.mjs.

// Appending one character at a time.
export function buildText(n: i32): i32 {
  let text: string = "";
  for (let i: i32 = 0; i < n; i++) {
    text += "a";
  }
  return text.length;
}

// Reading characters by index.
export function countLetters(repeats: i32): i32 {
  let text: string = "";
  for (let i: i32 = 0; i < 1000; i++) {
    text += "abcde";
  }
  let count: i32 = 0;
  for (let r: i32 = 0; r < repeats; r++) {
    for (let i: i32 = 0; i < text.length; i++) {
      if (text[i] === "a") {
        count++;
      }
    }
  }
  return count;
}

// Turning numbers into text and joining it.
export function formatNumbers(n: i32): i32 {
  let total: i32 = 0;
  for (let i: i32 = 0; i < n; i++) {
    const line: string = `item ${i}: ${i * 0.5}`;
    total += line.length;
  }
  return total;
}

// A string passed in from JavaScript and handed back.
export function echo(text: string): string {
  return text;
}
