"""Attacks narrowing of unions. Writes many small random functions full of
`typeof` and null checks, assignments, loops, jumps and closures, using union
variables without much care. Those the checker accepts must behave exactly like
JS: an unsound narrowing would make the Wasm stop on `unreachable!()`.

usage: python3 -I narrow_unions.py <seed> <work dir> <tsrs binary>
"""
import json
import random
import re
import subprocess
import sys

seed, work, tsrs = int(sys.argv[1]), sys.argv[2], sys.argv[3]
R = random.Random(seed)

# name -> declared type
TYPES = {
    "u": "number | string | boolean | null",
    "v": "number | string | boolean",
    "w": "number | string | null",
    "x": "i32 | string",
    "k": "number | string | boolean | null",  # never reassigned
}
CHANGING = ["u", "v", "w", "x"]
ALL = list(TYPES)


def tags(v):
    t = TYPES[v]
    found = []
    if "number" in t or "i32" in t:
        found.append("number")
    if "string" in t:
        found.append("string")
    if "boolean" in t:
        found.append("boolean")
    return found


def check(v):
    choices = [f'typeof {v} === "{t}"' for t in tags(v)] * 2 + [f'typeof {v} !== "{t}"' for t in tags(v)]
    if "null" in TYPES[v]:
        choices += [f"{v} === null", f"{v} !== null", f"null !== {v}"]
    return R.choice(choices)


def uses(v):
    """Statements that only make sense once `v` is known to be something."""
    found = []
    for t in tags(v):
        if t == "number":
            more = [f"acc = (acc * 7 + {v}) % 100003;", f"{{ const y: number = {v}; text += `n${{y}}`; }}"]
            if v != "x":
                more.append(f"acc += {v} * 2;")
            found.append((t, more))
        elif t == "string":
            found.append((t, [f"acc += {v}.length;", f"text += {v}.slice(0, 2);", f"{{ const s: string = {v}; text += s; }}"]))
        else:
            found.append((t, [f"if ({v}) {{ acc += 1; }}", f"{{ const b: boolean = !{v}; text += `b${{b}}`; }}"]))
    return found


def condition(depth):
    v = R.choice(ALL)
    if depth > 0 and R.random() < 0.45:
        form = R.choice(["and", "or", "not", "guard", "guard"])
        if form == "not":
            return f"!({condition(depth - 1)})"
        if form == "guard":
            t = R.choice(tags(v))
            test = {"number": f"{v} > 2", "string": f"{v}.length < 4", "boolean": f"{v} === {v}"}[t]
            if t == "boolean":
                test = f"!{v}"
            return R.choice([f'typeof {v} === "{t}" && {test}', f'typeof {v} !== "{t}" || {test}'])
        op = "&&" if form == "and" else "||"
        return f"({condition(depth - 1)}) {op} ({condition(depth - 1)})"
    return R.choice([check(v), check(v), check(v), "q", f"p > {R.randint(0, 5)}"])


class Function:
    def __init__(self):
        self.count = 0
        # The variables closures may assign in this function.
        self.assignable = [v for v in CHANGING if R.random() < 0.15]

    def value(self, v):
        pick = []
        for t in tags(v):
            pick += {"number": [f"p + {R.randint(0, 3)}" if v != "x" else f"{R.randint(0, 9)}"],
                     "string": ['"s"', '"longer"'], "boolean": ["q", "p > 2"]}[t]
        if "null" in TYPES[v]:
            pick += ["null", "null"]
        if R.random() < 0.25:
            return R.choice(ALL)
        if v in ("u", "v") and R.random() < 0.3:
            return f"make(p + {R.randint(-3, 3)})" + (' ?? "d"' if v == "v" else "")
        return R.choice(pick)

    def assignment(self):
        v = R.choice(CHANGING)
        return f"{v} = {self.value(v)};"

    def use(self):
        v = R.choice(ALL)
        t, options = R.choice(uses(v))
        statement = R.choice(options)
        pick = R.random()
        if pick < 0.5:
            return [f'if (typeof {v} === "{t}") {{', f"  {statement}", "}"]
        if pick < 0.62 and v != "k":
            compound = {"number": f"{v} += 1;", "string": f"{v} += \"+\";", "boolean": f"{v} = !{v};"}[t]
            return [compound]
        return [statement]

    def other(self):
        v = R.choice(ALL)
        choices = [f"text += show({v});"]
        if "null" not in TYPES[v]:
            choices.append(f"text += `${{{v}}}`;")
        else:
            choices.append(f'text += `${{{v} ?? {R.choice(["u", "v", "w"])} ?? false}}`;')
        target = R.choice(ALL)
        choices.append(f"{{ const t: {TYPES[target]} = {v}; text += show(t); }}")
        return R.choice(choices)

    def closure_line(self):
        if R.random() < 0.35 and self.assignable:
            v = R.choice(self.assignable)
            return [f"{v} = {self.value(v)};"]
        return self.use()

    def closure(self, depth, in_loop, indent):
        self.count += 1
        c = f"c{self.count}"
        pad = "  " * indent
        lines = [f"{pad}const {c}: () => void = (): void => {{"]
        for _ in range(R.randint(1, 3)):
            lines += [f"{pad}  {line}" for line in self.closure_line()]
        lines.append(pad + "};")
        for _ in range(R.randint(0, 2)):
            lines += self.statement(depth - 1, in_loop, indent)
        return lines + [f"{pad}{c}();"]

    def simple(self, in_loop):
        jumps = ["return `${acc}|${text}`;"] + (["break;", "continue;"] * 2 if in_loop else [])
        pick = R.random()
        if pick < 0.35:
            return self.use()
        if pick < 0.42:
            return [R.choice(jumps)]
        if pick < 0.52:
            return [self.other()]
        return [self.assignment()]

    def block(self, depth, in_loop, indent):
        lines = []
        for _ in range(R.randint(1, 3)):
            lines += self.statement(depth, in_loop, indent)
        return lines

    def statement(self, depth, in_loop, indent):
        pad = "  " * indent
        if depth <= 0 or R.random() < 0.45:
            return [pad + line for line in self.simple(in_loop)]
        if R.random() < 0.08:
            return [pad + "{"] + self.closure(depth, in_loop, indent + 1) + [pad + "}"]
        form = R.choice(["if", "if", "if", "ifelse", "guard", "guard", "for", "while", "until"])
        if form in ("if", "ifelse"):
            lines = [f"{pad}if ({condition(2)}) {{"] + self.block(depth - 1, in_loop, indent + 1)
            if form == "ifelse":
                lines += [f"{pad}}} else {{"] + self.block(depth - 1, in_loop, indent + 1)
            return lines + [pad + "}"]
        if form == "guard":
            jump = R.choice(["return `${acc}|${text}`;"] + (["break;", "continue;"] if in_loop else []))
            return [f"{pad}if ({condition(1)}) {{", f"{pad}  {jump}", pad + "}"]
        self.count += 1
        g = f"g{self.count}"
        if form == "for":
            return [f"{pad}for (let {g}: i32 = 0; {g} < {R.randint(0, 3)}; {g}++) {{"] + \
                self.block(depth - 1, True, indent + 1) + [pad + "}"]
        if form == "until":
            # Leaving the loop normally proves what its condition denies.
            v = R.choice(CHANGING)
            t, options = R.choice(uses(v))
            value = {"number": "1" if v == "x" else "p", "string": '"z"', "boolean": "q"}[t]
            return [f"{pad}let {g}: i32 = 0;", f'{pad}while (typeof {v} !== "{t}") {{', f"{pad}  {g}++;",
                    f"{pad}  if ({g} > 6) {{ return `${{acc}}`; }}", f"{pad}  if ({g} > 2) {{ {v} = {value}; }}"] + \
                self.block(depth - 1, True, indent + 1) + [pad + "}", pad + R.choice(options)]
        head = condition(2)
        return [f"{pad}let {g}: i32 = 0;", f"{pad}while (({head}) && {g} < 4) {{", f"{pad}  {g}++;"] + \
            self.block(depth - 1, True, indent + 1) + [pad + "}"]


HEADER = """function make(value: i32): number | string | boolean | null {
  if (value % 4 === 0) {
    return null;
  }
  if (value % 4 === 1) {
    return `m${value}`;
  }
  if (value % 4 === 2) {
    return value > 3;
  }
  return value / 2;
}

function show(value: number | string | boolean | null): string {
  if (value === null) {
    return "_";
  }
  return `<${value}>`;
}
""".split("\n")

functions = {}
for index in range(6000):
    f = Function()
    body = ['  let acc: number = 0;', '  let text: string = "";',
            "  let u: number | string | boolean | null = make(p);",
            '  let v: number | string | boolean = make(p + 1) ?? "v";',
            '  let w: number | string | null = null;', '  if (q) { w = p; } else { w = "w"; }',
            '  let x: i32 | string = "x";', "  if (p > 2) { x = 5; }",
            "  const k: number | string | boolean | null = make(p + 2);"]
    for _ in range(R.randint(1, 5)):
        body += f.statement(3, False, 1)
    functions[f"f{index}"] = [f"export function f{index}(p: i32, q: boolean): string {{"] + body + \
        ["  return `${acc}|${text}|${show(u)}${show(v)}${show(w)}${x}`;", "}", ""]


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
for attempt in range(3):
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
    sys.exit("still rejected after three rounds")
using = sum(1 for t in functions.values() if re.search(r"acc (\+)?= |\.length|\.slice|const [ysb]: ", "\n".join(t)))
json.dump({"names": list(functions), "total": total, "using": using}, open(f"{work}/accepted.json", "w"))
