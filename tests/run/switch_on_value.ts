// `switch` on a property, a method result or any other value, not only a variable.

interface Job {
  status: "new" | "busy" | "done";
  priority: number;
}

class Machine {
  state: "idle" | "run" = "idle";
  jobs: Job[] = [];

  step(): number {
    switch (this.state) {
      case "idle":
        this.state = "run";
        return 1;
      case "run":
        this.state = "idle";
        return 2;
    }
  }

  label(): string {
    switch (this.jobs.length) {
      case 0:
        return "empty";
      case 1:
      case 2:
        return "few";
      default:
        return "many";
    }
  }
}

function parity(n: number): string {
  switch (n % 2) {
    case 0:
      return "even";
    default:
      return "odd";
  }
}

export function jobs(): string {
  const list: Job[] = [
    { status: "new", priority: 1 },
    { status: "done", priority: 5 },
    { status: "busy", priority: 3 },
  ];
  let out = "";
  for (const j of list) {
    switch (j.status) {
      case "new":
        out += "n";
        break;
      case "busy":
        out += "b";
        break;
      case "done":
        out += "d";
        break;
    }
    switch (j.priority) {
      case 5:
        out += "!";
        break;
      default:
        out += ".";
    }
  }
  return out;
}

export function machine(n: number): string {
  const m = new Machine();
  let out = "";
  for (let i = 0; i < n; i++) out += m.step();
  m.jobs.push({ status: "new", priority: 0 });
  return out + m.label() + m.state;
}

export function parities(n: number): string {
  switch (parity(n)) {
    case "even":
      return "e" + n;
    case "odd":
      return "o" + n;
  }
  return "";
}
