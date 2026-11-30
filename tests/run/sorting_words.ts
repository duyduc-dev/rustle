// `localeCompare`, which JavaScript answers.

type Mode = "on" | "Off" | "auto";

interface Person {
  name: string;
  age: i32;
}

export function ordered(line: string): string {
  const words: string[] = line.split(" ");
  words.sort((a: string, b: string): number => a.localeCompare(b));
  return words.join("|");
}

export function compared(a: string, b: string): number {
  return a.localeCompare(b);
}

export function people(line: string): string {
  const all: Person[] = line.split(" ").map((name: string, at: i32): Person => ({ name: name, age: at % 3 }));
  all.sort((a: Person, b: Person): number => (a.age !== b.age ? b.age - a.age : a.name.localeCompare(b.name)));
  return all.map((p: Person): string => `${p.name}:${p.age}`).join();
}

// Longer than one piece of the copy to JavaScript.
export function long_(times: i32): string {
  const a: string = "ab😀é".repeat(times);
  const b: string = a + "z";
  return `${a.localeCompare(b)} ${b.localeCompare(a)} ${a.localeCompare(a + "")} ${a.length}`;
}

export function modes(first: Mode, second: Mode): string {
  return `${first.localeCompare(second)} ${first.localeCompare("on") < 0}`;
}
