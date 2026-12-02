// Fields with a plain value need no type, as in TypeScript.

class Cursor {
  position = 0;
  step = -1.5;
  label = "start";
  quiet = false;
  private hidden = 7;
  seen = new Map<string, number>();
  names = new Set<string>();

  advance(by: number): number {
    this.position += by;
    this.label = this.label + ">";
    this.seen.set(this.label, this.position);
    this.names.add(this.label);
    return this.position + this.hidden;
  }

  describe(): string {
    return `${this.label}@${this.position} ${this.step} ${this.quiet} ${this.seen.size} ${this.names.size}`;
  }
}

export function walk(steps: number): string {
  const cursor = new Cursor();
  let total = 0;
  for (let i = 0; i < steps; i++) {
    total += cursor.advance(2);
  }
  cursor.quiet = total > 10;
  return `${total} ${cursor.describe()}`;
}
