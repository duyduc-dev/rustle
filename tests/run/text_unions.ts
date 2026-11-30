// Types made of literal texts, and `switch` on a string.

type Mode = "on" | "off" | "auto";
type Quiet = "off" | "auto";
type Direction = "up" | "down" | "left" | "right";

interface Device {
  name: string;
  mode: Mode;
  last: Mode | null;
}

class Switchboard {
  history: Mode[] = [];
  current: Mode = "off";

  turn(mode: Mode): string {
    this.history.push(this.current);
    this.current = mode;
    return this.history.join(",") + ">" + this.current;
  }
}

const start: Mode = "auto";
let latest: Mode = "off";

function next(mode: Mode): Mode {
  switch (mode) {
    case "off":
      return "on";
    case "on":
      return "auto";
    case "auto":
      return "off";
  }
}

export function cycle(mode: Mode, times: i32): string {
  let out: string = mode;
  let current: Mode = mode;
  for (let i: i32 = 0; i < times; i++) {
    current = next(current);
    out += " " + current;
  }
  latest = current;
  return `${out} ${latest} ${start}`;
}

export function echo(mode: Mode): Mode {
  return mode;
}

export function describe(mode: Mode): string {
  let text: string = "";
  switch (mode) {
    case "on":
    case "auto":
      text = "working";
      break;
    default:
      text = "idle";
  }
  return `${text} ${mode.toUpperCase()} ${mode.length} ${mode[0]} ${mode === "on"} ${"off" !== mode}`;
}

export function words(line: string): string {
  let out: string = "";
  let count: i32 = 0;
  for (const word of line.split(" ")) {
    switch (word) {
      case "stop":
        out += "!";
        break;
      case "skip":
      case "pass":
        continue;
      case "héllo":
      case "😀":
        out += "?";
        break;
      case "":
        out += "_";
    }
    switch (word) {
      case "go": {
        out += ">";
        break;
      }
      default: {
        out += ".";
      }
    }
    count++;
  }
  return `${out} ${count}`;
}

function quiet(mode: Mode): Quiet | null {
  if (mode === "off") {
    return "off";
  }
  return mode === "auto" ? "auto" : null;
}

export function narrowed(mode: Mode): string {
  const chosen: Quiet | null = quiet(mode);
  const wider: Mode = chosen ?? "on";
  const text: string = chosen ?? "none";
  const maybe: string | null = chosen;
  const either: string | number = wider;
  let out: string = `${wider} ${text} ${maybe === null} ${typeof either === "string"}`;
  if (chosen !== null) {
    const kept: Mode = chosen;
    switch (chosen) {
      case "off":
        out += " (off)";
        break;
      case "auto":
        out += " (auto)";
        break;
    }
    out += ` ${kept}`;
  }
  return out;
}

export function collections(steps: i32): string {
  const modes: Mode[] = ["on", "off", "auto"];
  const picked: Mode[] = [];
  for (let i: i32 = 0; i < steps; i++) {
    picked.push(modes[i % modes.length]);
  }
  const counts: Map<Mode, i32> = new Map();
  for (const mode of picked) {
    counts.set(mode, (counts.get(mode) ?? 0) + 1);
  }
  const seen: Set<Mode> = new Set(picked);
  const names: string[] = picked.map((mode: Mode): string => mode.charAt(0));
  const first: Mode = picked.at(0) ?? "auto";
  const found: Mode | null = picked.find((mode: Mode): boolean => mode === "auto") ?? null;
  const all: Mode[] = [...picked, "on"];
  const sorted: Mode[] = all.slice().sort((a: Mode, b: Mode): number => (a < b ? -1 : a > b ? 1 : 0));
  console.log(modes, first, counts, seen);
  return `${names.join("")} ${first} ${found ?? "-"} ${all.includes("auto")} ${all.indexOf("off")} ${sorted.join()} ${seen.has("on")} ${[...counts.keys()].join("|")}`;
}

export function objects(name: string): string {
  const device: Device = { name: name, mode: "on", last: null };
  device.last = device.mode;
  device.mode = "off";
  const copy: Device = { ...device, mode: "auto" };
  const board: Switchboard = new Switchboard();
  board.turn(copy.mode);
  const path: string = board.turn(device.last ?? "off");
  const { mode, last }: Device = copy;
  const again: Mode = mode;
  const way: Direction = name.length > 1 ? "up" : "down";
  const run: (to: Direction) => string = (to: Direction): string => to + "!";
  console.log(device, copy);
  return `${device.mode} ${copy.last ?? "-"} ${path} ${again} ${last === device.last} ${run(way)} ${copy.mode < device.mode}`;
}
