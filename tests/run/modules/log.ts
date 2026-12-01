// What ran, in order: each file notes itself when it is loaded.

let trace: string = "";

export function note(step: string): i32 {
  trace += step + ";";
  return trace.length;
}

export function history(): string {
  return trace;
}
