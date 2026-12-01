"""Random programs using spread, optional properties, default values, `?.` and
`??`, destructuring,
literal texts, `switch` on strings, and loops over strings and positions, all
around shared objects that change meanwhile. What matters most is the order in
which things are read and written. Wasm must agree with JS.

usage: python3 -I gen_features.py <seed> <out dir>
"""
import json
import random
import sys

seed, out = int(sys.argv[1]), sys.argv[2]
R = random.Random(seed)

MODES = ['"a"', '"bb"', '"a long mode name"', '"é😀"']
TEXTS = ['""', '"x"', '"yz"', '"a"', '"bb"', '"😀!"', '"a long mode name"', '"é😀"', '"seven.."', '"eight..."']

HEADER = """type Mode = "a" | "bb" | "a long mode name" | "é😀";

interface Item {
  n: i32;
  tag: string;
  list: i32[];
  next: Item | null;
  mode: Mode;
  extra?: i32;
}

let counter: i32 = 0;
let trace: string = "";

function tick(label: string): i32 {
  counter = (counter + 1) % 97;
  trace += label;
  return counter;
}

function make(n: i32): Item {
  return { n: n, tag: "m", list: [n], next: null, mode: "bb" };
}

function bump(item: Item): i32 {
  item.n = (item.n + 7) % 101;
  item.tag = (item.tag + "!").slice(0, 12);
  if (item.list.length < 12) {
    item.list.push(item.n);
  }
  item.mode = item.n % 2 === 0 ? "a" : "é😀";
  return item.n;
}

function maybeGiven(n?: i32, m?: i32): string {
  return `[${n ?? -7},${m === undefined}]`;
}

function given(a: i32 = tick("A"), b: string = `${tick("B")}`, c: i32[] = [counter, tick("C")]): string {
  return `(${a},${b},${c.join()})`;
}

class Holder {
  held: Item;
  count: i32;

  constructor(held: Item = make(tick("K")), count: i32 = tick("N")) {
    this.held = held;
    this.count = count;
  }
}

class Tally {
  static count: i32 = 0;
  static marks: string = "";
  static readonly step: i32 = 3;
  static held: Item | null = null;
  private static calls: i32 = 0;

  static add(label: string): i32 {
    Tally.calls++;
    Tally.marks = (Tally.marks + label).slice(-12);
    Tally.count = (Tally.count + Tally.step) % 101;
    return Tally.count + (Tally.calls > 0 ? 1 : 0);
  }
}

class Meter {
  stored: i32 = 0;
  log: string = "";

  get value(): i32 {
    this.log = (this.log + "g").slice(-10);
    return this.stored;
  }
  set value(next: i32) {
    this.log = (this.log + "s").slice(-10);
    this.stored = next % 101;
  }
  get double(): i32 {
    return this.value * 2;
  }
}

interface Doer {
  run(by: i32): string;
  extra?(): i32;
}

function gather(first: i32, ...rest: i32[]): string {
  rest.push(first);
  return `${first}:${rest.join("+")}`;
}

function doer(item: Item, label: string): Doer {
  let uses: i32 = 0;
  const made: Doer = {
    run(by) {
      uses++;
      item.n = (item.n + by) % 101;
      return `${label}${uses}${item.n}`;
    },
  };
  if (item.n % 2 === 0) {
    made.extra = (): i32 => tick("x") + uses;
  }
  return made;
}

let grid: i32[][] = [[0], [1, 2]];

// Changes the grid in the middle of a read of it, and gives a position.
function churn(by: i32): i32 {
  if (grid.length > 4) grid = [[by % 2]];
  grid.push([by, by + 1]);
  grid[0] = [(by + grid.length) % 2, by];
  return by % 2;
}

// Takes its arguments apart, then changes the objects they came from.
function taken({ n, tag: t, list, mode }: Item, other: Item, { n: m, extra }: Item = make(tick("T"))): string {
  const before = `${n}${t}${list.length}${mode}`;
  bump(other);
  const grown = (): void => {
    n += m;
    t += "'";
  };
  grown();
  list.push(n);
  return `${before}|${n}${t}${other.n}${other.tag}${list.join()}${extra ?? -1}`;
}

function look(list: readonly i32[], rows: readonly (readonly i32[])[]): string {
  const more: i32[] = list.concat([counter], list);
  more.reverse();
  return `${list.join()}:${list.length}:${list.indexOf(3)}:${more.slice(1, 6).join()}:${rows.flat().slice(0, 8).join()}`;
}

function cut(list: i32[]): i32[] {
  return list.slice(0, 12);
}

function show(item: Item): string {
  return `{${item.n} ${item.tag} ${item.list.join()} ${item.mode} ${item.next?.n ?? -1} ${item.extra ?? -7}}`;
}
"""

class Program:
    def __init__(self):
        self.count = 0

    def name(self, prefix):
        self.count += 1
        return f"{prefix}{self.count}"

    def number(self, depth):
        simple = [str(R.randint(0, 9)), "one.n", "k", "nums.length", "text.length", "counter"]
        if depth <= 0 or R.random() < 0.35:
            return R.choice(simple)
        d = depth - 1
        v = self.name("v")
        return R.choice([
            f"(({self.number(d)} + {self.number(d)}) % 101)",
            f"(nums.at({self.number(d)} - 3) ?? {self.number(d)})",
            f"(maybe?.n ?? {self.number(d)})",
            f"(maybe?.next?.n ?? {self.number(d)})",
            f"(maybe?.list.length ?? {self.number(d)})",
            f'tick("{R.choice("xyz")}")',
            f"bump({self.item(d)})",
            f"(map.get({self.string(d)}) ?? {self.number(d)})",
            f"({self.boolean(d)} ? {self.number(d)} : {self.number(d)})",
            f"(0 + nums.findLastIndex(({v}: i32): boolean => {v} < {self.number(d)}))",
            f"((items.findLast(({v}: Item): boolean => {v}.n < {self.number(d)}) ?? null)?.n ?? {R.randint(0, 9)})",
            f"({self.item(d)}.n)",
            f"({self.item(d)}.extra ?? {self.number(d)})",
            f"(maybe?.extra ?? {self.number(d)})",
        ])

    def item(self, depth):
        if depth <= 0 or R.random() < 0.35:
            return R.choice(["one", "two", "(items.at(k % 3) ?? one)", "holder.held"])
        d = depth - 1
        return R.choice([
            f"make({self.number(d)})",
            f"(maybe ?? {self.item(d)})",
            f"(items.at({self.number(d)} % 5) ?? {self.item(d)})",
            f"({self.boolean(d)} ? {self.item(d)} : {self.item(d)})",
        ])

    def literal(self, depth):
        """An object literal, which needs its type from where it goes."""
        d = depth - 1
        fields = [f"n: {self.number(d)}", f"tag: {self.string(d)}.slice(0, 12)", f"list: {self.array(d)}",
                  f"next: {self.nullable(d)}", f"mode: {self.mode(d)}"]
        if R.random() < 0.5:
            fields.append(f"extra: {self.extra(d)}")
        R.shuffle(fields)
        if R.random() < 0.15:
            return "{ " + ", ".join(fields) + " }"
        optional = [field for field in fields if field.startswith("extra:")]
        # An optional property may stand before a `...` that keeps it.
        parts = optional if R.random() < 0.3 else []
        for _ in range(R.randint(1, 3)):
            parts.append(f"...{self.item(d)}")
            parts += R.sample(fields, R.randint(0, 2))
        # A property may be written once, and only after the last `...` it follows.
        kept, seen = [], set()
        for part in reversed(parts):
            if part.startswith("..."):
                kept.append(part)
                continue
            key = part.split(":")[0]
            if key not in seen:
                seen.add(key)
                kept.append(part)
        kept.reverse()
        # As in TS, nothing written may stand before a `...`.
        last = max(i for i, part in enumerate(kept) if part.startswith("..."))
        kept = [part for i, part in enumerate(kept)
                if part.startswith("...") or part.startswith("extra:") or i > last]
        return "{ " + ", ".join(kept) + " }"

    def extra(self, depth):
        """A value for the optional property."""
        return R.choice(["undefined", self.number(depth - 1), f"{self.item(depth - 1)}.extra",
                         self.optional(depth - 1)])

    def optional(self, depth):
        """An `i32 | undefined`, straight from where it comes."""
        d = depth - 1
        return R.choice(["maybe?.extra", "maybe?.n", "maybe?.next?.n", f"map.get({self.string(d)})",
                         f"nums.at({self.number(d)} - 3)", f"items.at({self.number(d)})?.n",
                         "maybe?.list.at(-1)", "items.find((f: Item): boolean => f.n > k)?.extra"])

    def nullable(self, depth):
        return R.choice(["null", "maybe", "maybe?.next ?? null", "items.at(k) ?? null", self.item(depth - 1)])

    def array(self, depth):
        if depth <= 0 or R.random() < 0.3:
            return R.choice(["[...nums]", "[...one.list]", "[1, 2]", "cut([...two.list, ...nums])"])
        d = depth - 1
        parts = [R.choice([self.number(d), "...nums", "...one.list", "...set", "...map.values()",
                           f"...{self.item(d)}.list"]) for _ in range(R.randint(1, 4))]
        return f"cut([{', '.join(parts)}])"

    def string(self, depth):
        simple = R.choice(TEXTS + ["text", "one.tag", "one.mode", "mode"])
        if depth <= 0 or R.random() < 0.35:
            return simple
        d = depth - 1
        return R.choice([
            f"`${{{self.number(d)}}}${{{self.string(d)}}}`.slice(0, 20)",
            f"(maybe?.tag ?? {self.string(d)})",
            "given()",
            f"given({self.number(d)})",
            f"given({self.number(d)}, {self.string(d)})",
            f"given({self.number(d)}, {self.string(d)}, {self.array(d)})",
            f"[...{self.string(d)}].join(\"|\").slice(0, 20)",
            f"(text.at({self.number(d)} - 3) ?? {self.string(d)})",
            f"(Array.from({self.string(d)}).at(-1) ?? \"?\")",
            f"({self.string(d)} + {self.string(d)}).slice(0, 20)",
            f"show({self.item(d)}).slice(0, 40)",
            f"maybeGiven({R.choice(['', self.extra(d), f'{self.extra(d)}, {self.extra(d)}'])})",
        ])

    def mode(self, depth):
        if depth <= 0 or R.random() < 0.4:
            return R.choice(MODES + ["mode", "one.mode"])
        d = depth - 1
        return R.choice([f"(maybe?.mode ?? {self.mode(d)})", f"({self.boolean(d)} ? {self.mode(d)} : {self.mode(d)})",
                         f"{self.item(d)}.mode"])

    def boolean(self, depth):
        d = depth - 1
        if depth <= 0:
            return R.choice(["k < 3", "maybe === null", "k % 2 === 0"])
        return R.choice([
            f"{self.number(d)} < {self.number(d)}",
            f"text === {R.choice(TEXTS)}",
            f"{self.item(d)}.mode === {R.choice(MODES)}",
            f"set.has({self.number(d)})",
            "maybe !== null",
            f"{self.item(d)} === {self.item(d)}",
            f"{self.item(d)}.extra === undefined",
            f"map.get({self.string(d)}) === {self.number(d)}",
            f"maybe?.extra === {self.optional(d)}",
            f"items.at({self.number(d)}) === undefined",
            f"nums.at({self.number(d)} - 3) !== {self.number(d)}",
            f"{self.item(d)}.extra === {self.number(d)}",
        ])

    def block(self, depth, indent, most=3):
        lines = []
        for _ in range(R.randint(1, most)):
            lines += self.statement(depth, indent)
        return lines

    def counted(self, depth, pad, indent):
        """A loop whose counter has no type: a `number`, which tsrs keeps as an
        integer where only the loop changes it and no closure holds it."""
        i, step = self.name("w"), R.choice([1, 1, 2, 3])
        over = R.choice(["nums", "text", "items"])
        # What the body adds must move the same way, or the loop might not end.
        onward = "+="
        if R.random() < 0.5:
            header = f"let {i} = {R.choice(['0', '1', 'k % 3'])}; {i} < {over}.length && {i} < 6; {i} += {step}"
        else:
            onward = "-="
            header = f"let {i} = {over}.length - 1; {i} >= {R.choice(['0', '1', '-0.5'])}; {i} -= {step}"
        read = f"{over}[{i}].n" if over == "items" else f"{over}[{i}]"
        before = f"{over}[{i} - 1].n" if over == "items" else f"{over}[{i} - 1]"
        lines = [f"{pad}for ({header}) {{", f"{pad}  if ({i} < {over}.length && {i} >= 0) {{",
                 f"{pad}    trace += `${{{read}}}`;", f"{pad}    if ({i} > 0) {{",
                 f"{pad}      trace += `${{{before}}}`;", f"{pad}    }}"]
        if over == "nums":
            lines.append(R.choice([f"{pad}    nums[{i}] += 1;", f"{pad}    nums[{i}]++;",
                                   f"{pad}    nums[{i}] = tick(\"w\");", f"{pad}    nums[{i}] += tick(\"v\");"]))
        lines.append(f"{pad}  }}")
        # `1 / x` tells `-0`, which a remainder can be, from `0`.
        lines.append(f"{pad}  trace += `,${{1 / (({i} - {R.randint(0, 5)}) % {R.choice([1, 2, 3, -2])})}}`;")
        lines.append(f"{pad}  trace += `,${{{i}}},${{{i} * 2}},${{{i} / 4}},${{{i} % 3}},${{{i} === {self.number(1)}}},${{{i} < {self.number(1)} - 1}}`;")
        extra = R.random()
        if extra < 0.1:
            lines.append(f"{pad}  trace += `${{((): number => {i} + 1)()}}`;")
        elif extra < 0.15:
            lines.append(f"{pad}  if ({i} === 2) {{ ((): void => {{ {i} {onward} {step}; }})(); }}")
        elif extra < 0.2:
            lines += [f"{pad}  if ({i} === 2) {{", f"{pad}    {i} {onward} {step};", f"{pad}  }}"]
        elif extra < 0.35:
            lines += [f"{pad}  if ({i} === {R.randint(0, 3)}) {{", f"{pad}    continue;", f"{pad}  }}"]
        return lines + self.block(depth - 1, indent + 1, 2) + [f"{pad}}}"]

    def statement(self, depth, indent):
        pad = "  " * indent
        d = 2
        kinds = ["trace", "trace", "nums", "one", "maybe", "link", "push", "destructure", "chars", "text", "mode",
                 "set", "map", "box", "literal", "literal", "extra", "extra", "lookup", "lookup", "view", "taken", "tally", "meter", "doer", "grid", "pushing", "gathering"]
        if depth > 0:
            kinds += ["if", "loop", "entries", "modes", "strings", "pairs", "counted", "counted", "codes", "untyped", "truthy", "taken_apart"]
        kind = R.choice(kinds)
        if kind == "trace":
            return [f"{pad}trace += `${{{R.choice([self.number(d), self.string(d)])}}};`;"]
        if kind == "nums":
            return [f"{pad}nums = {self.array(d)};"]
        if kind == "one":
            return [f"{pad}{R.choice(['one', 'two'])} = {self.item(d)};"]
        if kind == "gathering":
            return [f"{pad}trace += gather({self.number(d)} & 7) + gather(tick(\"r\"), ...grid[0], {self.number(d)} & 3, ...grid[grid.length - 1]);"]
        if kind == "pushing":
            n = self.name("q")
            add = R.choice(["push", "unshift"])
            return [f"{pad}{{", f"{pad}  const {n}: i32[] = [{self.number(d)} & 7];",
                    f"{pad}  trace += `${{{n}.{add}(tick(\"p\") % 5, ...{n}, {self.number(d)} & 3, ...{n})}}`;",
                    f"{pad}  trace += `${{{n}.{add}(...grid[0], {n}.pop()!)}}${{{n}.{add}()}}:${{{n}.join()}};`;",
                    f"{pad}}}"]
        if kind == "grid":
            at = f"{self.number(1)} % grid.length"
            at = f"(({at}) + grid.length) % grid.length"
            return [f"{pad}trace += `${{grid[{at}][0]}}${{grid[grid[0][0] % grid.length][grid[0].length - 1]}}`;",
                    f"{pad}trace += `${{grid[churn(tick(\"g\") & 7)][churn(grid.length) % 1]}}${{grid[grid.length - 1][0]}}`;",
                    f"{pad}trace += `${{grid[0][churn({self.number(1)} & 3) % grid[0].length]}}${{grid[{at}].length}};`;"]
        if kind == "doer":
            n = self.name("d")
            return [f"{pad}{{", f"{pad}  const {n} = doer({self.item(d)}, {self.string(1)});",
                    f"{pad}  trace += {n}.run({self.number(d)} % 7) + {n}.run(tick(\"r\"));",
                    f"{pad}  trace += `${{{n}.extra?.() ?? -1}}`;", f"{pad}}}"]
        if kind == "meter":
            bumped = f"((): i32 => {{ meter.value = {self.number(1)} % 11; return {self.number(1)} % 7; }})()"
            return [f"{pad}" + R.choice([f"meter.value = {self.number(d)} % 101;", f"meter.value += {bumped};",
                                        f"meter.value -= meter.double % 13;", "meter.value++;", f"meter = new Meter();",
                                        f"meter.value = meter.value * 3 + {bumped};"]),
                    f"{pad}trace += `[${{meter.value}},${{meter.double}},${{meter.log}}]`;"]
        if kind == "tally":
            return [f"{pad}" + R.choice([f"Tally.count = {self.number(d)} % 101;", f"Tally.count += Tally.add({self.string(d)});",
                                        f"Tally.held = {self.nullable(d)};", f"Tally.marks += Tally.marks.length > 9 ? \"\" : \"m\";",
                                        f"trace += `${{Tally.held?.tag ?? \"-\"}}${{Tally.add(\"x\")}}`;", "Tally.count++;"]),
                    f"{pad}trace += `<${{Tally.count}},${{Tally.marks}},${{Tally.step}}>`;"]
        if kind == "taken":
            first = self.item(d)
            second = R.choice([first, self.item(d)])
            third = R.choice(["", f", {self.item(d)}", f", {first}"])
            return [f"{pad}trace += taken({first}, {second}{third});", f"{pad}if (one.list.length > 8) {{",
                    f"{pad}  one.list = [counter];", f"{pad}}}"]
        if kind == "view":
            v = self.name("r")
            return [f"{pad}{{", f"{pad}  const {v}: readonly i32[] = {R.choice(['nums', 'one.list', self.array(d)])};",
                    f"{pad}  nums.push({self.number(d)});", f"{pad}  one.list.push(counter);",
                    f"{pad}  trace += look({v}, [{v}, nums]);", f"{pad}  if (nums.length > 6) {{",
                    f"{pad}    nums.shift();", f"{pad}  }}", f"{pad}  if (one.list.length > 6) {{",
                    f"{pad}    one.list.shift();", f"{pad}  }}", f"{pad}}}"]
        if kind == "lookup":
            n, c = self.name("o"), self.name("c")
            found = R.choice([f"items.find(({n}f: Item): boolean => {n}f.n < {self.number(d)})",
                              f"items.at({self.number(d)})", f"maybe?.next ?? undefined"])
            return [f"{pad}{{", f"{pad}  const {n}: i32 | undefined = {self.optional(d)};",
                    f"{pad}  const {c}: Item | undefined = {found};",
                    f"{pad}  trace += `${{{n} ?? -1}}${{{c}?.tag ?? \"-\"}}${{{n} === {self.optional(d)}}}`;",
                    f"{pad}  if ({c} !== undefined) {{", f"{pad}    bump({c});", f"{pad}  }}", f"{pad}}}"]
        if kind == "extra":
            if R.random() < 0.3:
                return [f"{pad}{R.choice(['one', 'two'])}.extra ??= {self.number(d)};"]
            return [f"{pad}{R.choice(['one', 'two', 'holder.held'])}.extra = {self.extra(d)};"]
        if kind == "literal":
            target = R.choice(["one", "two", "holder.held", "items[k % 3]"])
            return [f"{pad}{target} = {self.literal(d)};"]
        if kind == "maybe":
            return [f"{pad}maybe = {self.nullable(d)};"]
        if kind == "link":
            n = self.name("m")
            return [f"{pad}{{", f"{pad}  const {n}: Item | null = items.at(k % 4) ?? null;", f"{pad}  if ({n} !== null) {{",
                    f"{pad}    {n}.next = {self.nullable(d)};", f"{pad}  }}", f"{pad}}}"]
        if kind == "push":
            return [f"{pad}maybe?.list.push({self.number(d)});"]
        if kind == "destructure":
            n, t, m = self.name("n"), self.name("t"), self.name("m")
            return [f"{pad}{{", f"{pad}  const {{ n: {n}, tag: {t}, mode: {m} }}: Item = {self.item(d)};",
                    f"{pad}  trace += `${{{n}}}${{{t}}}${{{self.number(d)}}}${{{m}}};`;", f"{pad}}}"]
        if kind == "chars":
            c = self.name("c")
            return [f"{pad}for (const {c} of {self.string(d)}) {{", f"{pad}  trace += {c} + \",\";", f"{pad}}}"]
        if kind == "text":
            return [f"{pad}text = {self.string(d)};"]
        if kind == "mode":
            return [f"{pad}mode = {self.mode(d)};"]
        if kind == "set":
            return [f"{pad}set.add({self.number(d)});"]
        if kind == "map":
            return [f"{pad}map.set({self.string(d)}, {self.number(d)});"]
        if kind == "box":
            args = R.choice(["", self.item(d), f"{self.item(d)}, {self.number(d)}"])
            return [f"{pad}holder = new Holder({args});", f"{pad}trace += `${{holder.count}}`;"]
        if kind == "if":
            return [f"{pad}if ({self.boolean(d)}) {{"] + self.block(depth - 1, indent + 1) + [f"{pad}}} else {{"] \
                + self.block(depth - 1, indent + 1) + [f"{pad}}}"]
        if kind == "loop":
            i = self.name("i")
            return [f"{pad}for (let {i}: i32 = 0; {i} < {R.randint(1, 3)}; {i}++) {{"] \
                + self.block(depth - 1, indent + 1) + [f"{pad}}}"]
        if kind == "truthy":
            n = self.name("y")
            one = lambda: R.choice([self.number(1), self.string(1), "maybe", "maybe?.n", "maybe?.tag", "maybe?.extra",
                                    "nums", "one.next", f"({self.number(1)} % 3)", f"({self.number(1)} / 2 - 1)",
                                    "map.get(\"a\")", "holder.held", "text.slice(1)", "maybe?.list.length"])
            condition = lambda: R.choice([one(), f"!{one()}", f"!!{one()} && {one()}", f"{one()} || {one()}",
                                          f"Boolean({one()}) === Boolean({one()})", self.boolean(1)])
            # From a property, so that nothing is known about it yet.
            either = R.choice([f"{self.string(1)} || {self.string(1)}", f"maybe?.tag || {self.string(1)}",
                               f"({self.number(1)} % 3) || {self.number(1)}", f"maybe?.extra || {self.number(1)} % 2 || tick(\"o\")",
                               "maybe?.tag || (tick(\"p\") > 5 ? one.tag : \"\") || String(nums.length)"])
            sure = f"{pad}  if (maybe) {{ trace += `${{maybe!.n}}${{(maybe as Item).tag}}`; }}\n{pad}  const {n}f: ((v: i32) => string) | undefined = {self.number(1)} % 2 === 0 ? (v) => `<${{v}}>` : undefined;\n{pad}  trace += {n}f?.(tick(\"c\")) ?? \"_\";\n{pad}  {n}f?.(tick(\"d\"));"
            return [f"{pad}{{", sure, f"{pad}  trace += `{{${{{either}}}}}`;", f"{pad}  const {n}: Item | null = holder.held;",
                    f"{pad}  if ({n} && {condition()}) {{", f"{pad}    trace += {n}.tag;", f"{pad}  }}",
                    f"{pad}  if (!{n} || {condition()}) {{", f"{pad}    trace += \"0\";", f"{pad}  }} else {{",
                    f"{pad}    trace += {n}.n;", f"{pad}  }}",
                    f"{pad}  trace += `${{{condition()} ? 1 : 0}}${{!{one()}}}`;",
                    f"{pad}  if ({condition()}) {{"] + self.block(depth - 1, indent + 2, 2) + [f"{pad}  }}", f"{pad}}}"]
        if kind == "taken_apart":
            n = self.name("z")
            return [f"{pad}{{", f"{pad}  const {n}list: i32[] = {self.array(d)};",
                    f"{pad}  const [{n}a = {self.number(1)} % 9, , {n}b = tick(\"z\"), ...{n}rest] = {n}list;",
                    f"{pad}  const {{ extra: {n}e = tick(\"e\") + {n}a % 7, tag: {n}t }} = {self.item(d)};",
                    f"{pad}  const {{ n: {n}n, list: [] = [] = [] }} = one;" if False else f"{pad}  const {{ n: {n}n }} = one;",
                    f"{pad}  {n}rest.push({n}n);",
                    f"{pad}  trace += `${{{n}a}}${{{n}b}}${{{n}rest.join()}}${{{n}e}}${{{n}t}}${{{n}list.length}}`;",
                    f"{pad}}}"]
        if kind == "untyped":
            # Arrow functions that leave out their types.
            n = self.name("u")
            wanted = R.choice(["number[]", "i32[]"])
            return [f"{pad}{{",
                    f"{pad}  const {n}: {wanted} = nums.map((v) => v + {self.number(1)} % 9);",
                    f"{pad}  const {n}sum = {n}.reduce((s, v, at) => s + v * at, {R.randint(0, 3)});",
                    f"{pad}  const {n}text = items.map(({{ tag, n }}) => `${{tag}}${{n}}`);",
                    f"{pad}  {n}.sort((a, b) => b - a);",
                    f"{pad}  items.forEach((item, at) => (trace += at % 2 === 0 ? item.tag : `${{tick(\"u\")}}`));",
                    f"{pad}  const {n}big = (limit: i32) => {n}.filter((v) => v > limit).length;",
                    f"{pad}  trace += `${{{n}.join()}}${{{n}sum}}${{{n}text.join()}}${{{n}big(2)}}${{nums.some((v) => v > k)}}`;",
                    f"{pad}}}"]
        if kind == "codes":
            n = self.name("q")
            ty, value = R.choice([("i32", f"{self.number(d)} % 5 - 1"), ("number", f"({self.number(d)} % 7) / 2 - 1")])
            numbers = ["-1", "0", "1", "2", "3"] if ty == "i32" else ["-1", "-0.5", "0", "0.5", "1", "1.5", "2"]
            lines = [f"{pad}{{", f"{pad}  const {n}: {ty} = {value};", f"{pad}  switch ({n}) {{"]
            picked = R.sample(numbers, R.randint(1, 4))
            for case in picked:
                if R.random() < 0.25 and case != picked[-1]:
                    lines.append(f"{pad}    case {case}:")
                    continue
                lines += [f"{pad}    case {case}: {{"] + self.block(depth - 1, indent + 3, 2) \
                    + [f"{pad}      break;", f"{pad}    }}"]
            if R.random() < 0.5:
                lines += [f"{pad}    default: {{", f"{pad}      trace += \"#\";", f"{pad}    }}"]
            return lines + [f"{pad}  }}", f"{pad}}}"]
        if kind == "counted":
            return self.counted(depth, pad, indent)
        if kind == "entries":
            i, v = self.name("i"), self.name("v")
            return [f"{pad}for (const [{i}, {v}] of nums.entries()) {{", f"{pad}  if ({i} > 3) {{",
                    f"{pad}    break;", f"{pad}  }}", f"{pad}  trace += `${{{i}}}=${{{v}}},`;"] \
                + self.block(depth - 1, indent + 1, 2) + [f"{pad}}}"]
        if kind == "pairs":
            a, b = self.name("a"), self.name("b")
            return [f"{pad}for (const [{a}, {b}] of map) {{", f"{pad}  trace += `${{{a}}}:${{{b}}},`;",
                    f"{pad}  if (map.size > 4) {{", f"{pad}    map.delete({a});", f"{pad}  }}", f"{pad}}}"]
        if kind == "modes":
            n = self.name("m")
            lines = [f"{pad}{{", f"{pad}  const {n}: Mode = {self.mode(d)};", f"{pad}  switch ({n}) {{"]
            cases = MODES[:]
            R.shuffle(cases)
            with_default = R.random() < 0.4
            if with_default:
                cases = cases[: R.randint(0, 3)]
            for case in cases:
                lines += [f"{pad}    case {case}: {{"] + self.block(depth - 1, indent + 3, 2) \
                    + [f"{pad}      break;", f"{pad}    }}"]
            if with_default:
                lines += [f"{pad}    default: {{"] + self.block(depth - 1, indent + 3, 2) + [f"{pad}    }}"]
            return lines + [f"{pad}  }}", f"{pad}}}"]
        n = self.name("s")
        lines = [f"{pad}{{", f"{pad}  const {n}: string = {self.string(d)};", f"{pad}  switch ({n}) {{"]
        for case in R.sample(TEXTS, R.randint(1, 5)):
            lines += [f"{pad}    case {case}: {{"] + self.block(depth - 1, indent + 3, 2) \
                + [f"{pad}      break;", f"{pad}    }}"]
        if R.random() < 0.5:
            lines += [f"{pad}    default: {{", f"{pad}      trace += \"?\";", f"{pad}    }}"]
        return lines + [f"{pad}  }}", f"{pad}}}"]


program = Program()
text = HEADER.split("\n")
calls = {}
for index in range(80):
    body = ["  counter = 0;", '  trace = "";', "  let meter: Meter = new Meter();", "  Tally.count = k % 5;", '  Tally.marks = "";', "  Tally.held = null;", "  let one: Item = make(k);", "  let two: Item = make(5);",
            "  const items: Item[] = [one, two, make(9)];", "  let maybe: Item | null = k % 2 === 0 ? two : null;",
            "  let nums: i32[] = [k, 4];", f"  let text: string = {R.choice(TEXTS)};",
            f"  let mode: Mode = {R.choice(MODES)};", "  const set: Set<i32> = new Set<i32>([k]);",
            "  const map: Map<string, i32> = new Map<string, i32>();", "  let holder: Holder = new Holder(one);"]
    for _ in range(R.randint(4, 12)):
        body += program.statement(2, 1)
    body.append("  return `${trace}|${counter}|${show(one)}${show(two)}${show(holder.held)}|${nums.join()}|"
                "${text}|${mode}|${[...set].join()}|${[...map.keys()].join()}|${maybe?.tag ?? \"-\"}`;")
    # Both ways of writing an exported function.
    if index % 2 == 0:
        text += [f"export function g{index}(k: i32): string {{"] + body + ["}", ""]
    else:
        text += [f"export const g{index} = (k: i32): string => {{"] + body + ["};", ""]
    calls[f"g{index}"] = [[0], [1], [2], [7]]

with open(f"{out}/fuzz.ts", "w", encoding="utf-8") as handle:
    handle.write("\n".join(text))
with open(f"{out}/cases.json", "w", encoding="utf-8") as handle:
    json.dump({"calls": calls}, handle)
