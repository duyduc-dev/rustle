// A class of an imported file, which has a name that the importing file uses too.

export class Ids {
  static next: i32 = 1;
  private static readonly prefix: string = "id";
  static take(): string {
    const taken = `${Ids.prefix}-${Ids.next}`;
    Ids.next++;
    return taken;
  }
}

export class Point {
  static readonly origin: string = "far";
}
