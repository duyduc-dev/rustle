// `static get` and `static set`: `Class.name` calls them.

class Settings {
  private static level: number = 1;
  static log: string = "";

  static get doubled(): number {
    return Settings.level * 2;
  }

  static get current(): number {
    return Settings.level;
  }

  static set current(value: number) {
    Settings.log += "set" + value + ";";
    Settings.level = value < 0 ? 0 : value;
  }

  static get name(): string {
    return "settings";
  }

  static bump(): number {
    Settings.current = Settings.current + 1;
    return Settings.doubled;
  }
}

export function read(): number {
  return Settings.doubled;
}

export function change(n: number): number {
  Settings.current = n;
  return Settings.current * 100 + Settings.bump();
}

export function trail(): string {
  return Settings.name + ":" + Settings.log;
}
