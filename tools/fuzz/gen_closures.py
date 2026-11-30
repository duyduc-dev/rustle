"""Random programs full of closures: captured variables changed from both sides,
functions stored in variables, arrays and fields, loop variables, `this`, and
callbacks that change the array they run over. Wasm must agree with JS.

usage: python3 -I gen_closures.py <seed> <out dir>
"""
import json
import random
import sys

seed, out = int(sys.argv[1]), sys.argv[2]
R = random.Random(seed)

HEADER = """class Acc {
  total: number;
  listener: ((d: number) => void) | null;

  constructor(start: number) {
    this.total = start;
    this.listener = null;
  }

  listen(listener: (d: number) => void): void {
    this.listener = listener;
  }

  emit(d: number): void {
    const listener: ((d: number) => void) | null = this.listener;
    if (listener !== null) {
      listener(d);
    }
  }

  reader(): () => number {
    return (): number => this.total;
  }

  addAll(values: number[]): void {
    values.forEach((v: number): void => {
      this.total = (this.total + v) % 1009;
    });
  }
}

function twice(x: number): number {
  return (x * 2) % 1009;
}
"""


class Scope:
    def __init__(self, numbers, calls, strings=()):
        self.numbers = list(numbers)  # readable number variables
        self.calls = calls  # may call stored functions (no risk of recursion)
        self.strings = list(strings)

    def child(self, extra=(), stored=False, strings=()):
        return Scope(self.numbers + list(extra), self.calls and not stored, self.strings + list(strings))


class Program:
    def __init__(self):
        self.count = 0

    def name(self, prefix):
        self.count += 1
        return f"{prefix}{self.count}"

    def number(self, scope, depth):
        simple = [str(R.randint(-5, 20)), "a", "b", "p", "obj.total"] + scope.numbers
        if depth <= 0 or R.random() < 0.4:
            return R.choice(simple)
        form = R.choice(["add", "mul", "call", "reduce", "iife", "reader", "direct", "find", "length", "text", "map"])
        if form == "add":
            return f"(({self.number(scope, depth - 1)} + {self.number(scope, depth - 1)}) % 1009)"
        if form == "mul":
            return f"(({self.number(scope, depth - 1)} * {self.number(scope, depth - 1)}) % 997)"
        if form == "call" and scope.calls:
            if R.random() < 0.6:
                return f"f({self.number(scope, depth - 1)})"
            return f"pick(fs, {self.number(scope, depth - 1)})"
        if form == "reduce":
            t, v = self.name("t"), self.name("v")
            index = self.name("k") if R.random() < 0.3 else None
            params = f"{t}: number, {v}: number" + (f", {index}: number" if index else "")
            inner = scope.child([t, v] + ([index] if index else []))
            return (f"xs.reduce(({params}): number => ({t} + {self.number(inner, depth - 1)}) % 1009, "
                    f"{self.number(scope, depth - 1)})")
        if form == "iife":
            v = self.name("v")
            return f"(({v}: number): number => {self.number(scope.child([v]), depth - 1)})({self.number(scope, depth - 1)})"
        if form == "reader":
            return "obj.reader()()"
        if form == "direct":
            return f"twice({self.number(scope, depth - 1)})"
        if form == "find":
            v = self.name("v")
            return f"(0 + xs.findIndex(({v}: number): boolean => {self.boolean(scope.child([v]), depth - 1)}))"
        if form == "length":
            return R.choice(["(0 + xs.length)", "(0 + fs.length)", "(0 + s.length)"])
        if form == "text" and scope.strings:
            return f"(0 + {R.choice(scope.strings)}.length)"
        if form == "map":
            v = self.name("v")
            return (f"xs.map(({v}: number): number => {self.number(scope.child([v]), depth - 1)})"
                    f".reduce(add, 0)")
        return R.choice(simple)

    def boolean(self, scope, depth):
        form = R.choice(["lt", "lt", "eq", "some", "every", "not"])
        if depth > 0 and form in ("some", "every"):
            v, i = self.name("v"), self.name("i")
            params = f"{v}: number" + (f", {i}: i32" if R.random() < 0.3 else "")
            return f"xs.{form}(({params}): boolean => {self.boolean(scope.child([v]), depth - 1)})"
        if depth > 0 and form == "not":
            return f"!({self.boolean(scope, depth - 1)})"
        op = "===" if form == "eq" else R.choice(["<", ">", "<=", ">="])
        return f"{self.number(scope, depth - 1)} {op} {self.number(scope, depth - 1)}"

    def block(self, scope, depth, in_loop, indent, most=3):
        lines = []
        for _ in range(R.randint(1, most)):
            lines += self.statement(scope, depth, in_loop, indent)
        return lines

    def statement(self, scope, depth, in_loop, indent):
        pad = "  " * indent
        e = lambda s=scope: self.number(s, 2)
        simple = [
            lambda: [f"a = {e()};"],
            lambda: [f"b += {e()};", "b %= 1009;"],
            lambda: [f"p = {e()};"],
            lambda: [f"s += `${{{e()}}},`;", "s = s.slice(0, 60);"],
            lambda: [f"if (xs.length < 9) {{", f"  xs.push({e()});", "}"],
            lambda: [f"obj.addAll(xs);"],
        ]
        if scope.calls:
            simple += [lambda: [f"obj.emit({e()});"], lambda: [f"a = f({e()});"]]
        if depth <= 0 or R.random() < 0.3:
            return [pad + line for line in R.choice(simple)()]
        form = R.choice(["if", "for", "for", "forof", "each", "each", "set_f", "push_f", "push_f",
                         "listen", "filter", "map", "local", "local", "obj"])
        if form == "if":
            lines = [f"{pad}if ({self.boolean(scope, 2)}) {{"] + self.block(scope, depth - 1, in_loop, indent + 1)
            if R.random() < 0.4:
                lines += [f"{pad}}} else {{"] + self.block(scope, depth - 1, in_loop, indent + 1)
            return lines + [pad + "}"]
        if form == "for":
            i = self.name("i")
            inner = scope.child([i])
            body = self.block(inner, depth - 1, True, indent + 1)
            extra = []
            if R.random() < 0.7:
                extra.append([f"if (fs.length < 7) {{", f"  fs.push((): number => ({i} * 10 + {self.number(inner.child(stored=True), 1)}) % 1009);", "}"])
            pick = R.random()
            if pick < 0.2:
                extra.append([f"if ({i} % 2 === 0) {{", f"  {i}++;", "}"])
            elif pick < 0.35:
                g = self.name("skip")
                extra.append([f"const {g}: () => void = (): void => {{", f"  {i}++;", "};", f"{g}();"])
            elif pick < 0.55:
                extra.append([f"if ({self.boolean(inner, 1)}) {{", "  continue;", "}"])
            for chunk in extra:
                at = R.choice([0, len(body)])
                body[at:at] = [pad + "  " + line for line in chunk]
            return [f"{pad}for (let {i}: i32 = 0; {i} < {R.randint(1, 4)}; {i}++) {{"] + body + [pad + "}"]
        if form == "forof":
            v = self.name("v")
            inner = scope.child([v])
            kind = R.choice(["const", "let"])
            body = []
            if kind == "let" and R.random() < 0.6:
                body.append(f"{pad}  {v} += 1;")
            body += self.block(inner, depth - 1, True, indent + 1)
            if R.random() < 0.5:
                body += [f"{pad}  if (fs.length < 7) {{", f"{pad}    fs.push((): number => {v});", f"{pad}  }}"]
            if kind == "let" and R.random() < 0.4:
                body.append(f"{pad}  {v} += 100;")
            return [f"{pad}for ({kind} {v} of xs) {{"] + body + [pad + "}"]
        if form == "each":
            v, i = self.name("v"), self.name("k")
            inner = scope.child([v])
            params = f"{v}: number" + (f", {i}: i32" if R.random() < 0.3 else "")
            return [f"{pad}xs.forEach(({params}): void => {{"] + self.block(inner, depth - 1, False, indent + 1) + [pad + "});"]
        if form == "set_f":
            v, prev = self.name("v"), self.name("prev")
            inner = scope.child([v], stored=True)
            lines = [f"{pad}const {prev}: (x: number) => number = f;",
                     f"{pad}f = ({v}: number): number => {{"]
            if R.random() < 0.6:
                lines += self.block(inner, depth - 2, False, indent + 1, 2)
            call = f"{prev}({v})" if R.random() < 0.7 else v
            return lines + [f"{pad}  return ({call} + {self.number(inner, 1)}) % 1009;", pad + "};"]
        if form == "push_f":
            inner = scope.child(stored=True)
            lines = [f"{pad}if (fs.length < 7) {{", f"{pad}  fs.push((): number => {{"]
            if R.random() < 0.6:
                lines += self.block(inner, depth - 2, False, indent + 2, 2)
            return lines + [f"{pad}    return {self.number(inner, 2)};", f"{pad}  }});", pad + "}"]
        if form == "listen":
            d = self.name("d")
            inner = scope.child([d], stored=True)
            return [f"{pad}obj.listen(({d}: number): void => {{"] + self.block(inner, depth - 2, False, indent + 1, 2) + [pad + "});"]
        if form == "filter":
            v = self.name("v")
            return [f"{pad}xs = xs.filter(({v}: number): boolean => {self.boolean(scope.child([v]), 2)});"]
        if form == "map":
            v = self.name("v")
            if R.random() < 0.25:
                return [f"{pad}xs = xs.map({R.choice(['twice', 'f' if scope.calls else 'twice'])});"]
            return [f"{pad}xs = xs.map(({v}: number): number => {{",
                    *([f"{pad}  if (xs.length < 9) {{", f"{pad}    xs.push({v});", f"{pad}  }}"] if R.random() < 0.3 else []),
                    *(self.statement(scope.child([v]), depth - 2, False, indent + 1)),
                    f"{pad}  return {self.number(scope.child([v]), 2)};", pad + "});"]
        if form == "local":
            n, w, g = self.name("n"), self.name("w"), self.name("g")
            lines = [f"{pad}let {n}: number = {e()};", f"{pad}let {w}: string = \"w\";",
                     f"{pad}const {g}: () => void = (): void => {{",
                     f"{pad}  {n} = ({n} + {self.number(scope.child([n], stored=True), 1)}) % 1009;",
                     f"{pad}  {w} += `${{{n}}}`;",
                     f"{pad}  {w} = {w}.slice(0, 20);", pad + "};"]
            inner = scope.child([n], strings=[w])
            for _ in range(R.randint(1, 3)):
                lines += R.choice([[f"{pad}{g}();"], [f"{pad}{n} += 2;"], [f"{pad}{w} += \".\";"]])
            if R.random() < 0.5:
                lines += [f"{pad}if (fs.length < 7) {{", f"{pad}  fs.push((): number => ({n} + {w}.length) % 1009);", f"{pad}}}"]
            lines += self.statement(inner, depth - 1, in_loop, indent)
            lines += [f"{pad}s += `${{{w}}}|${{{n}}};`;", f"{pad}s = s.slice(0, 60);"]
            return ["  " * indent + "{"] + ["  " + line for line in lines] + [pad + "}"]
        if form == "obj":
            return [f"{pad}obj = new Acc({e()});"]
        raise AssertionError(form)


text = HEADER.split("\n")
text += """
function add(total: number, v: number): number {
  return (total + v) % 1009;
}

function pick(list: (() => number)[], at: number): number {
  let seen: i32 = 0;
  for (const read of list) {
    if (seen >= at % 7) {
      return read();
    }
    seen++;
  }
  return 0;
}
""".split("\n")

calls = {}
for index in range(150):
    program = Program()
    scope = Scope([], True)
    body = [
        "  let a: number = p;", "  let b: number = 1;", "  let s: string = \"\";",
        "  let xs: number[] = [p, 3, 5];", "  const fs: (() => number)[] = [];",
        "  let f: (x: number) => number = twice;", "  let obj: Acc = new Acc(p);",
    ]
    for _ in range(R.randint(4, 10)):
        body += program.statement(scope, 4, False, 1)
    result = ("  return `${a} ${b} ${p} ${s} ${f(1)} ${obj.total} ${xs.reduce(add, 0)} ${xs.length} "
              "${fs.reduce((t: string, read: () => number): string => `${t}${read()},`, \"\")}`;")
    text += [f"export function g{index}(p: number): string {{"] + body + [result, "}", ""]
    calls[f"g{index}"] = [[0], [1], [7], [-4], [100]]

open(f"{out}/fuzz.ts", "w").write("\n".join(text))
json.dump({"calls": calls}, open(f"{out}/cases.json", "w"))
