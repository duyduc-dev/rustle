// Getters and setters.

let seen: string = "";

function note(label: string, value: i32): i32 {
  seen += `${label}${value};`;
  return value;
}

class Size {
  width: i32 = 2;
  height: i32 = 3;
  private stored: number = 0;
  private words: string[] = [];
  private held: Size | null = null;

  get area(): i32 {
    note("area", this.width);
    return this.width * this.height;
  }

  get ratio(): number {
    return this.width / this.height;
  }

  get value(): number {
    note("get", 0);
    return this.stored;
  }
  set value(next: number) {
    note("set", 0);
    this.stored = next < 0 ? 0 : next;
  }

  get text(): string {
    return this.words.join(" ");
  }
  set text(next: string) {
    this.words = next.split(",");
  }

  get list(): string[] {
    return this.words;
  }

  get inner(): Size | null {
    return this.held;
  }
  set inner(next: Size | null) {
    this.held = next;
  }

  set square(side: i32) {
    this.width = side;
    this.height = side;
  }

  get describe(): (label: string) => string {
    return (label: string): string => `${label} ${this.width}x${this.height}`;
  }

  grow(by: i32): i32 {
    this.value = by;
    this.value += this.area;
    this.value++;
    return this.area;
  }
}

class Temperature {
  celsius: number;
  constructor(celsius: number) {
    this.celsius = 0;
    // The fields all have values, so the setter may run.
    this.fahrenheit = celsius * 1.8 + 32;
  }
  get fahrenheit(): number {
    return this.celsius * 1.8 + 32;
  }
  set fahrenheit(next: number) {
    this.celsius = (next - 32) / 1.8;
  }
}

function area({ area, ratio }: Size): number {
  return area + ratio;
}

export function reading(n: i32): string {
  seen = "";
  const size = new Size();
  size.width += n;
  const { area: first, text: none }: Size = size;
  const maybe: Size | null = n > 0 ? size : null;
  console.log(size, first, none);
  return `${size.area} ${size.ratio} ${first} ${maybe?.area ?? -1} ${area(size)} ${size.describe("size")} ${seen}`;
}

export function writing(n: number): string {
  seen = "";
  const size = new Size();
  size.value = n;
  size.value += note("added", 5);
  size.value -= 1;
  size.value *= 3;
  size.value /= 4;
  size.value %= 5;
  size.value++;
  size.value--;
  size.text = "a,b,c";
  size.text += ",d";
  size.list.push("e");
  size.square = 4;
  return `${size.value} ${size.text} ${size.list.length} ${size.area} ${size.grow(2)} ${seen}`;
}

export function chained(n: i32): string {
  const outer = new Size();
  outer.inner = new Size();
  const inner = outer.inner;
  if (inner !== null) {
    inner.square = n;
    inner.value += n;
  }
  outer.inner ??= new Size();
  const found = outer.inner?.inner ?? null;
  const t = new Temperature(n);
  t.fahrenheit += 9;
  return `${outer.inner?.area ?? -1} ${outer.inner?.value ?? -1} ${found === null} ${t.celsius} ${t.fahrenheit}`;
}
