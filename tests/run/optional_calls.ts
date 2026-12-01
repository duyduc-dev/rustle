// `f?.()`, `**=` and the two clocks.

interface Watcher {
  changed?: (value: i32) => void;
  name: string;
  next: Watcher | null;
}

let seen: string = "";

function note(value: i32): i32 {
  seen += `<${value}>`;
  return value;
}

function run(task?: () => void): string {
  task?.();
  return task === undefined ? "none" : "ran";
}

function pick(n: i32): ((value: i32) => i32) | null {
  return n > 0 ? (value: i32): i32 => value * n : null;
}

export function calls(n: i32): string {
  seen = "";
  const quiet: Watcher = { name: "q", next: null };
  const loud: Watcher = { name: "l", next: quiet, changed: (value) => (seen += `[${value}]`) };
  // The argument is only worked out if there is something to call.
  quiet.changed?.(note(1));
  loud.changed?.(note(2));
  const chosen: Watcher | null = n > 1 ? loud : n > 0 ? quiet : null;
  chosen?.changed?.(note(3));
  chosen?.next?.changed?.(note(4));
  const f = pick(n);
  const a: i32 = f?.(note(5)) ?? -1;
  const b: i32 | undefined = f?.(2);
  const ran = run(() => {
    seen += "!";
  });
  return `${a} ${b ?? -2} ${ran} ${run()} ${seen}`;
}

export function powers(x: number, n: number): string {
  let value = x;
  value **= n;
  const box: number[] = [x];
  box[0] = x ** 2;
  let other = 2;
  other **= 0.5;
  return `${value} ${box[0]} ${other}`;
}

export function clocks(): boolean {
  const day = Date.now();
  const start = performance.now();
  let spin = 0;
  for (let i = 0; i < 1000; i++) spin += i;
  const after = performance.now();
  return day > 1700000000000 && after >= start && Date.now() >= day && spin > 0;
}
