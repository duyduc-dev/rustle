// `for` counters that stay whole numbers, which tsrs keeps as integers, and
// loops that look alike but must stay `number`.

let calls = 0;

function double(n: number): number {
  calls++;
  return n * 2;
}

function build(n: i32): number[] {
  const items: number[] = [];
  for (let i = 0; i < n; i++) items.push(i * 1.5);
  return items;
}

export function indexing(n: i32): string {
  const items = build(n);
  let up = 0;
  for (let i = 0; i < items.length; i++) up = up * 3 + items[i];
  let down = 0;
  for (let i = items.length - 1; i >= 0; i--) down = down * 3 + items[i];
  let pairs = 0;
  for (let i = 1; i < items.length; i++) pairs += items[i] - items[i - 1] + i;
  let ahead = 0;
  for (let i = 0; i + 2 < items.length; i += 1) ahead += items[i + 2];
  for (let i = 0; i < items.length; i++) items[i] += i;
  for (let i = 0; i < items.length; i += 2) items[i] = i / 4;
  for (let i = 0; i < items.length; i++) items[i]++;
  for (let i = 0; i < items.length; i++) items[i] += double(i);
  return `${up} ${down} ${pairs} ${ahead} ${items.join()} ${calls > 0}`;
}

export function text(word: string): string {
  let reversed = "";
  for (let i = word.length - 1; i >= 0; i--) reversed += word[i];
  let codes = 0;
  for (let i = 0; i < word.length; i++) codes += word.charCodeAt(i) + word.charAt(i).length;
  return `${reversed} ${codes}`;
}

export function arithmetic(n: number): string {
  let total = 0;
  for (let i = 0; i < n; i++) total += i * 0.5 + (i % 3) - i / 7;
  let steps = "";
  for (let i = -6; i <= 6; i += 3) steps += `${i},${-i},${i === 0},${i / i};`;
  for (let i = 3; i > -4; i -= 2) steps += `${i * 0},${1 / (i - i)};`;
  for (let i: number = 0; i !== 5; i++) steps += i;
  for (let i = 2147483645; i < 2147483652; i++) steps += `,${i}`;
  for (let i = -2147483645; i > -2147483652; i -= 1024) steps += `,${i}`;
  for (let i = 0; ; i++) {
    if (i === 2) continue;
    if (i * i > n) {
      steps += ` stopped at ${i}`;
      break;
    }
  }
  console.log(total, steps.length);
  for (let i = 0; i < 3; i++) console.log(i, [i, i + 1]);
  return `${total} ${steps}`;
}

export function nested(n: i32): string {
  let seen = "";
  for (let i = 0; i < n; i++) {
    for (let j = i; j < n; j++) seen += `${i}${j} `;
    const row = [i];
    for (let i = row[0]; i < n; i += 2) seen += i;
    {
      const i = "inner";
      seen += i;
    }
  }
  return seen;
}

// None of these counters stays a whole number that only the loop changes.
export function others(n: i32): string {
  const items = build(n);
  let out = "";
  for (let i = 0.5; i < n; i++) out += i;
  for (let i = 0; i < n; i += 0.5) out += `,${i}`;
  for (let i = 0; i < n; i++) {
    if (i === 1) i += 2;
    out += `;${i}`;
  }
  for (let i = 0; i < items.length; i++) {
    const later = (): number => items[i] + i;
    out += `:${later()}`;
  }
  for (let i = 1; i < n * 50; i *= 3) out += `*${i}`;
  for (let i = 0; i < n; i += 5000) out += `+${i}`;
  const start = n / 2;
  for (let i = start; i < n; i++) out += `/${i}`;
  let kept = 0;
  while (kept < n) kept++;
  return `${out} ${kept}`;
}

// Arrow functions that read a counter get the value of their own round.
export function captured(n: i32): string {
  const items = build(n);
  const made: (() => number)[] = [];
  for (let i = 0; i < items.length; i++) made.push((): number => items[i] * 100 + i);
  let out = "";
  for (let i = made.length - 1; i >= 0; i--) out += `${made[i]()},`;
  for (let i = 0; i < n; i += 2) {
    const scaled = items.map((item: number): number => item + i);
    out += scaled.join(" ");
  }
  return out;
}

// One that assigns the counter keeps it a `number`.
export function moved(n: i32): string {
  let out = "";
  for (let i = 0; i < n; i++) {
    const skip = (): void => {
      i += 2;
    };
    if (i === 1) skip();
    out += `${i};`;
  }
  return out;
}

export function past(at: i32): number {
  const items = build(3);
  let total = 0;
  for (let i = at; i < 5; i++) total += items[i]; // stop: past
  return total;
}
