"""Attacks unions of objects and `switch`. Writes many small random functions full
of `kind` checks, switches, assignments, loops, jumps and closures. Those the
checker accepts must behave exactly like JS: an unsound narrowing would make the
Wasm stop on `unreachable!()`, and a wrongly translated `break` or `continue`
would change the result.

usage: python3 -I narrow_tagged.py <seed> <work dir> <tsrs binary>
"""
import json
import random
import re
import subprocess
import sys

seed, work, tsrs = int(sys.argv[1]), sys.argv[2], sys.argv[3]
R = random.Random(seed)

FIELDS = {"a": ["n", "s", "x"], "b": ["n", "y"], "c": ["s", "z"], "d": []}
NUMERIC = ["n", "x"]
TYPES = {"u": "ABCD", "v": "AB", "w": "ABCD | null", "k": "ABCD"}  # k is never reassigned
TAGS = {"u": "abcd", "v": "ab", "w": "abcd", "k": "abcd"}
CHANGING = ["u", "v", "w"]
ALL = list(TYPES)


def use(v, tag):
    """A statement that needs `v` to be of kind `tag`."""
    choices = [f"text += {v}.kind;"]
    for field in FIELDS[tag]:
        if field in NUMERIC:
            choices += [f"acc = (acc * 7 + {v}.{field}) % 100003;", f"{v}.{field} += 1;"]
        elif field == "z":
            choices += [f"if ({v}.z) {{ acc += 1; }}", f"{v}.z = !{v}.z;"]
        else:
            choices += [f"text += {v}.{field};", f"acc += {v}.{field}.length;"]
    return R.choice(choices)


def check(v):
    tag = R.choice(TAGS[v])
    choices = [f'{v}.kind === "{tag}"'] * 3 + [f'{v}.kind !== "{tag}"', f'"{tag}" === {v}.kind']
    if v == "w":
        return R.choice([f"w === null", f"w !== null", f"w !== null && {R.choice(choices)}",
                         f"w === null || {R.choice(choices)}"] + choices)
    return R.choice(choices)


def condition(depth):
    v = R.choice(ALL)
    if depth > 0 and R.random() < 0.4:
        form = R.choice(["and", "or", "not", "guard"])
        if form == "not":
            return f"!({condition(depth - 1)})"
        if form == "guard":
            tag = R.choice(TAGS[v])
            field = R.choice(FIELDS[tag] or ["kind"])
            test = {"n": f"{v}.n > 2", "x": f"{v}.x < 4", "s": f"{v}.s.length < 3", "y": f'{v}.y !== "y"',
                    "z": f"{v}.z", "kind": f'{v}.kind.length === 1'}[field]
            guard = R.choice([f'{v}.kind === "{tag}" && {test}', f'{v}.kind !== "{tag}" || {test}'])
            return f"w !== null && ({guard})" if v == "w" else guard
        op = "&&" if form == "and" else "||"
        return f"({condition(depth - 1)}) {op} ({condition(depth - 1)})"
    return R.choice([check(v), check(v), "q", f"p > {R.randint(0, 5)}", f"acc % 3 === {R.randint(0, 2)}"])


class Function:
    def __init__(self):
        self.count = 0
        self.assignable = [v for v in CHANGING if R.random() < 0.12]

    def value(self, v):
        tag = R.choice(TAGS[v])
        pick = [f"make{TYPES[v][:2] if v == 'v' else ''}(p + {R.randint(0, 5)})"] * 2
        pick += ['{ kind: "a", n: p, s: "lit", x: acc % 9 }']
        if v != "v":
            pick += ['{ kind: "d" }', '{ kind: "c", s: "see", z: q }', "u", "v", "k"]
        else:
            pick += ['{ y: "why", kind: "b", n: 3 }', "u", "k"]
        if v == "w":
            pick += ["null", "null", "w"]
        return R.choice(pick)

    def assignment(self):
        v = R.choice(CHANGING)
        return f"{v} = {self.value(v)};"

    def uses(self):
        v = R.choice(ALL)
        tag = R.choice(TAGS[v])
        statement = use(v, tag)
        pick = R.random()
        if pick < 0.74:
            guard = f'{v}.kind === "{tag}"'
            if v == "w":
                guard = f"w !== null && {guard}"
            return [f"if ({guard}) {{", f"  {statement}", "}"]
        if pick < 0.79:
            field = R.choice(["n", "s"])
            return [f"text += `${{{v}.{field}}}`;"]
        if pick < 0.93:
            return [f"text += show({v});"]
        if pick < 0.95:
            target = R.choice(["u", "v"])
            return [f"{{ const t: {TYPES[target]} = {v}; text += show(t) + t.kind; }}"]
        return [statement]

    def closure(self, depth, indent):
        self.count += 1
        c = f"c{self.count}"
        pad = "  " * indent
        lines = [f"{pad}const {c}: () => void = (): void => {{"]
        for _ in range(R.randint(1, 3)):
            if R.random() < 0.35 and self.assignable:
                target = R.choice(self.assignable)
                lines.append(f"{pad}  {target} = {self.value(target)};")
            else:
                lines += [f"{pad}  {line}" for line in self.uses()]
        lines.append(pad + "};")
        for _ in range(R.randint(0, 2)):
            lines += self.statement(depth - 1, False, False, indent)
        return lines + [f"{pad}{c}();"]

    def jumps(self, in_loop, in_switch):
        found = ["return `${acc}|${text}`;"]
        if in_loop:
            found += ["continue;"] * 3
        if in_loop or in_switch:
            found += ["break;"] * 3
        return found

    def simple(self, in_loop, in_switch):
        pick = R.random()
        if pick < 0.4:
            return self.uses()
        if pick < 0.47:
            # Only conditionally, so code after it stays reachable.
            return [f"if ({condition(1)}) {{", f"  {R.choice(self.jumps(in_loop, in_switch))}", "}"]
        if pick < 0.65:
            return [f'text += "{R.choice("123456789")}";']
        return [self.assignment()]

    def block(self, depth, in_loop, in_switch, indent):
        lines = []
        for _ in range(R.randint(1, 3)):
            lines += self.statement(depth, in_loop, in_switch, indent)
        return lines

    def switch(self, depth, in_loop, indent):
        pad = "  " * indent
        v = R.choice(["u", "v", "w", "k", "k", "u"])
        tags = list(TAGS[v])
        R.shuffle(tags)
        # Sometimes every member, sometimes only some.
        if R.random() < 0.4:
            tags = tags[: R.randint(1, len(tags))]
        groups = []
        while tags:
            take = R.choice([1, 1, 1, 2])
            groups.append([f'case "{t}":' for t in tags[:take]])
            tags = tags[take:]
        if R.random() < 0.4:
            groups.append(["default:"])
        lines = [f"{pad}switch ({v}.kind) {{"]
        for index, labels in enumerate(groups):
            brace = R.random() < 0.3
            lines += [f"{pad}  {label}" for label in labels[:-1]]
            lines.append(f"{pad}  {labels[-1]}" + (" {" if brace else ""))
            tag = re.search(r'"(\w)"', labels[0])
            if tag and len(labels) == 1 and R.random() < 0.6:
                lines.append(f"{pad}    {use(v, tag.group(1))}")
            lines += self.block(depth - 1, in_loop, True, indent + 2)
            last = index == len(groups) - 1
            if not last or R.random() < 0.5:
                jump = "break;" if R.random() < 0.7 else R.choice(self.jumps(in_loop, True))
                lines.append(f"{pad}    {jump}")
            if brace:
                lines.append(f"{pad}  }}")
        lines.append(pad + "}")
        if v == "w":
            return [f"{pad}if (w !== null) {{"] + ["  " + line for line in lines] + [pad + "}"]
        return lines

    def statement(self, depth, in_loop, in_switch, indent):
        pad = "  " * indent
        if depth <= 0 or R.random() < 0.4:
            return [pad + line for line in self.simple(in_loop, in_switch)]
        if R.random() < 0.06:
            return [pad + "{"] + self.closure(depth, indent + 1) + [pad + "}"]
        form = R.choice(["if", "if", "ifelse", "guard", "for", "while", "forof", "switch", "switch", "switch", "switch"])
        if form in ("if", "ifelse"):
            lines = [f"{pad}if ({condition(2)}) {{"] + self.block(depth - 1, in_loop, in_switch, indent + 1)
            if form == "ifelse":
                lines += [f"{pad}}} else {{"] + self.block(depth - 1, in_loop, in_switch, indent + 1)
            return lines + [pad + "}"]
        if form == "guard":
            return [f"{pad}if ({condition(1)}) {{", f"{pad}  {R.choice(self.jumps(in_loop, in_switch))}", pad + "}"]
        if form == "switch":
            return self.switch(depth, in_loop, indent)
        self.count += 1
        g = f"g{self.count}"
        if form == "for":
            return [f"{pad}for (let {g}: i32 = 0; {g} < {R.randint(0, 3)}; {g}++) {{"] + \
                self.block(depth - 1, True, False, indent + 1) + [pad + "}"]
        if form == "forof":
            return [f"{pad}for (const {g} of [make(p), make(p + 1), make(acc % 7)]) {{", f"{pad}  text += {g}.kind;",
                    f"{pad}  if ({g}.kind === \"a\") {{ u = {g}; }}"] + self.block(depth - 1, True, False, indent + 1) + [pad + "}"]
        head = condition(2)
        return [f"{pad}let {g}: i32 = 0;", f"{pad}while (({head}) && {g} < 4) {{", f"{pad}  {g}++;"] + \
            self.block(depth - 1, True, False, indent + 1) + [pad + "}"]


HEADER = """interface A { kind: "a"; n: number; s: string; x: number; }
interface B { kind: "b"; n: number; y: string; }
interface C { kind: "c"; s: string; z: boolean; }
interface D { kind: "d"; }
type AB = A | B;
type ABCD = AB | C | D;

function make(value: number): ABCD {
  if (value % 4 === 0) {
    return { kind: "a", n: value, s: `a${value}`, x: value / 2 };
  }
  if (value % 4 === 1) {
    return { kind: "b", n: value + 1, y: "y" };
  }
  if (value % 4 === 2) {
    return { kind: "c", s: "c", z: value > 3 };
  }
  return { kind: "d" };
}

function makeAB(value: number): AB {
  if (value % 2 === 0) {
    return { kind: "a", n: value, s: "ab", x: 1 };
  }
  return { kind: "b", n: value, y: "ba" };
}

function show(value: ABCD | null): string {
  if (value === null) {
    return "_";
  }
  switch (value.kind) {
    case "a":
      return `A${value.n}${value.s}${value.x}`;
    case "b":
      return `B${value.n}${value.y}`;
    case "c":
      return `C${value.s}${value.z}`;
    case "d":
      return "D";
  }
}
""".split("\n")

functions = {}
for index in range(5000):
    f = Function()
    body = ['  let acc: number = 0;', '  let text: string = "";', "  let u: ABCD = make(p);",
            "  let v: AB = makeAB(p);", "  let w: ABCD | null = null;", "  if (q) { w = make(p + 1); }",
            "  const k: ABCD = make(p + 2);"]
    for _ in range(R.randint(1, 5)):
        body += f.statement(3, False, False, 1)
    functions[f"f{index}"] = [f"export function f{index}(p: i32, q: boolean): string {{"] + body + \
        ["  return `${acc}|${text}|${show(u)}${show(v)}${show(w)}${show(k)}`;", "}", ""]


def write():
    lines = list(HEADER)
    owner = [None] * len(lines)
    for name, text in functions.items():
        lines += text
        owner += [name] * len(text)
    open(f"{work}/narrow.ts", "w").write("\n".join(lines))
    return owner


# The checker reports every error at once: drop the functions it rejects.
total = len(functions)
for attempt in range(4):
    owner = write()
    done = subprocess.run([tsrs, "build", "narrow.ts"], cwd=work, capture_output=True, text=True)
    if done.returncode == 0:
        break
    bad = {owner[int(line) - 1] for line in re.findall(r"^narrow\.ts:(\d+):\d+: error:", done.stderr, re.M)}
    if not bad or None in bad:
        errors = [l for l in done.stderr.splitlines() if "error" in l]
        sys.exit("BUILD FAILED\n" + "\n".join(errors[:10]) + "\n" + done.stderr[-3000:])
    for name in bad:
        del functions[name]
else:
    sys.exit("still rejected after four rounds")
accepted = ["\n".join(t) for t in functions.values()]
using = sum(1 for t in accepted if "switch (" in t)
json.dump({"names": list(functions), "total": total, "using": using}, open(f"{work}/accepted.json", "w"))
