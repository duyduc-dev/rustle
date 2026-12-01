// Method syntax in interfaces and object literals.

interface Greeter {
  greet(name: string): string;
  count(): i32;
  done?(total: i32): void;
}

interface Handlers {
  before(): void;
  after(value: i32): string;
}

let seen: string = "";

function make(prefix: string, loud: boolean): Greeter {
  let calls: i32 = 0;
  const greeter: Greeter = {
    greet(name) {
      calls++;
      return `${prefix} ${name}`;
    },
    count(): i32 {
      return calls;
    },
  };
  if (loud) {
    greeter.done = (total: i32): void => {
      seen += `done ${total};`;
    };
  }
  return greeter;
}

function drive(greeter: Greeter, names: string[]): string {
  const out = names.map((name) => greeter.greet(name));
  greeter.done?.(greeter.count());
  return out.join(",");
}

function run(handlers: Handlers): string {
  handlers.before();
  return handlers.after(2);
}

export function greetings(n: i32): string {
  seen = "";
  const quiet = make("hi", false);
  const loud = make("HEY", true);
  const names = ["a", "b", "c"].slice(0, n);
  return `${drive(quiet, names)} ${drive(loud, names)} ${quiet.count()} ${loud.count()} ${seen}`;
}

export function handled(n: i32): string {
  seen = "";
  const result = run({
    before() {
      seen += "before;";
    },
    after: (value) => `after ${value * n}`,
  });
  const swapped: Handlers = {
    before: () => {},
    after(value) {
      if (value > n) return "more";
      return "less";
    },
  };
  return `${result} ${run(swapped)} ${seen}`;
}
