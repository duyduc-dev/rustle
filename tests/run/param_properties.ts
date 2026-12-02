// `constructor(private x: T)` declares the field and assigns it.

class Token {
  constructor(
    public readonly kind: string,
    public text: string,
    private weight: number = 1,
  ) {}

  score(): number {
    return this.text.length * this.weight;
  }
}

class Stack {
  private items: number[] = [];
  count = 0;

  constructor(private limit: number, public label: string) {
    this.count = limit;
  }

  push(value: number): boolean {
    if (this.items.length >= this.limit) {
      return false;
    }
    this.items.push(value);
    return true;
  }

  size(): number {
    return this.items.length;
  }
}

export function scored(text: string, weight: number): string {
  const plain = new Token("word", text);
  const heavy = new Token("word", text, weight);
  heavy.text = heavy.text + "!";
  return `${plain.kind} ${plain.score()} ${heavy.text} ${heavy.score()}`;
}

export function pushed(limit: number, times: number): string {
  const stack = new Stack(limit, "s" + limit);
  let accepted = 0;
  for (let i = 0; i < times; i++) {
    if (stack.push(i)) {
      accepted += 1;
    }
  }
  return `${stack.label} ${stack.count} ${accepted} ${stack.size()}`;
}
