"""Attacks narrowing. Writes many small random functions full of null checks,
assignments, loops and jumps, using nullable variables without much care. Those
the checker accepts must behave exactly like JS: an unsound narrowing would make
the Wasm stop on `unwrap`.

usage: python3 -I narrow_closures.py <seed> <work dir> <tsrs binary> [undefined]
"""
import json
import random
import re
import subprocess
import sys

seed, work, tsrs = int(sys.argv[1]), sys.argv[2], sys.argv[3]
R = random.Random(seed)
NUMBERS = ["a", "b", "k"]
NODES = ["m", "n", "t"]
CHANGING = ["a", "b"]
CHANGING_NODES = ["m", "n"]


def condition(depth):
    v = R.choice(NUMBERS + NODES)
    atoms = [f"{v} !== null", f"{v} === null", f"null !== {v}", "q", f"p > {R.randint(0, 5)}"]
    if depth > 0 and R.random() < 0.45:
        form = R.choice(["and", "or", "not", "guard"])
        if form == "not":
            return f"!({condition(depth - 1)})"
        if form == "guard":
            # A use that relies on the left side.
            if v in NUMBERS:
                return R.choice([f"{v} !== null && {v} > 2", f"{v} === null || {v} < 4"])
            return R.choice([f"{v} !== null && {v}.value > 2", f"{v} === null || {v}.value < 4"])
        op = "&&" if form == "and" else "||"
        return f"({condition(depth - 1)}) {op} ({condition(depth - 1)})"
    return R.choice(atoms)


class Function:
    def __init__(self):
        self.guards = 0
        # The variables closures may assign in this function.
        self.assignable = [v for v in CHANGING + CHANGING_NODES if R.random() < 0.2]

    def closure_line(self):
        v = R.choice(NUMBERS + NODES)
        use = f"out = out * 7 + {v};" if v in NUMBERS else f"out = out * 5 + {v}.value;"
        pick = R.random()
        if pick < 0.35 and self.assignable:
            w = R.choice(self.assignable)
            return R.choice([f"{w} = null;", f"{w} = maybe(p + 1);" if w in NUMBERS else f"{w} = make(2);"])
        if pick < 0.55:
            return use
        return f"if ({v} !== null) {{ {use} }}"

    def closure(self, depth, in_loop, indent):
        self.guards += 1
        c = f"c{self.guards}"
        pad = "  " * indent
        lines = [f"{pad}const {c}: () => void = (): void => {{"]
        lines += [f"{pad}  {self.closure_line()}" for _ in range(R.randint(1, 3))] + [pad + "};"]
        for _ in range(R.randint(0, 2)):
            lines += self.statement(depth - 1, in_loop, indent)
        return lines + [f"{pad}{c}();"]

    def simple(self, in_loop):
        a, b = R.choice(CHANGING), R.choice(NUMBERS)
        m, n = R.choice(CHANGING_NODES), R.choice(NODES)
        choices = [
            f"{a} = null;", f"{a} = {b};", f"{a} = p + {R.randint(0, 3)};", f"{a} = maybe(p + {R.randint(-3, 3)});",
            f"{m} = null;", f"{m} = {n};", f"{m} = make({R.randint(0, 3)});",
            f"{m} = {{ value: p, next: {n} }};",
            f"out = out * 3 + ({a} ?? 9);", f"{a} = {a} ?? {b};",
        ]
        uses = [
            f"out = out * 7 + {a};", f"{a} += 1;", f"{a}++;", f"b = {b} + 1;", f"out = out * 7 + {b};", f"out = out * 5 + {n}.value;",
            f"out = out * 5 + {m}.value;", f"{m}.value += 1;", f"{m} = {m}.next;",
            f"out += total({m}.next);",
        ]
        jumps = ["return out;"] + (["break;", "continue;"] * 2 if in_loop else [])
        pick = R.random()
        if pick < 0.30:
            return R.choice(uses)
        if pick < 0.36:
            return R.choice(jumps)
        return R.choice(choices)

    def block(self, depth, in_loop, indent):
        lines = []
        for _ in range(R.randint(1, 3)):
            lines += self.statement(depth, in_loop, indent)
        return lines

    def statement(self, depth, in_loop, indent):
        pad = "  " * indent
        if depth <= 0 or R.random() < 0.45:
            return [pad + self.simple(in_loop)]
        if R.random() < 0.15:
            # In braces, so the closure's name stays local.
            return [pad + "{"] + self.closure(depth, in_loop, indent + 1) + [pad + "}"]
        if R.random() < 0.08:
            return [pad + "once((): void => {", f"{pad}  {self.closure_line()}", pad + "});"]
        form = R.choice(["if", "if", "if", "ifelse", "guard", "for", "while", "walk", "fornode", "until", "until"])
        if form in ("if", "ifelse"):
            lines = [f"{pad}if ({condition(2)}) {{"] + self.block(depth - 1, in_loop, indent + 1)
            if form == "ifelse":
                lines += [f"{pad}}} else {{"] + self.block(depth - 1, in_loop, indent + 1)
            return lines + [pad + "}"]
        if form == "guard":
            jump = R.choice(["return out;"] + (["break;", "continue;"] if in_loop else []))
            return [f"{pad}if ({condition(1)}) {{", f"{pad}  {jump}", pad + "}"]
        self.guards += 1
        g = f"g{self.guards}"
        if form == "until":
            # Nothing but `v === null` in the condition, so leaving the loop
            # normally proves `v`. The use afterwards relies on that.
            v = R.choice(CHANGING + CHANGING_NODES)
            value = g if v in NUMBERS else "make(2)"
            use = f"out = out * 7 + {v};" if v in NUMBERS else f"out = out * 5 + {v}.value;"
            reset = [f"{pad}{v} = null;"] if R.random() < 0.7 else []
            return reset + [f"{pad}let {g}: i32 = 0;", f"{pad}while ({v} === null) {{", f"{pad}  {g}++;",
                    f"{pad}  if ({g} > 6) {{ return out; }}", f"{pad}  if ({g} > 2) {{ {v} = {value}; }}"] + \
                self.block(depth - 1, True, indent + 1) + [pad + "}", pad + use]
        if form == "for":
            return [f"{pad}for (let {g}: i32 = 0; {g} < {R.randint(0, 3)}; {g}++) {{"] + \
                self.block(depth - 1, True, indent + 1) + [pad + "}"]
        # The guard counts first, so `continue` cannot loop forever.
        if form == "fornode":
            update = R.choice([f"{g} = {g}.next", f"{g} = {R.choice(NODES)}", f"out += {g}.value"])
            start = R.choice(NODES)
            return [f"{pad}let {g}n: i32 = 0;",
                    f"{pad}for (let {g}: Node | null = {start}; {g} !== null && {g}n < 4; {update}) {{",
                    f"{pad}  {g}n++;"] + self.block(depth - 1, True, indent + 1) + [pad + "}"]
        head = condition(2) if form == "while" else f"{R.choice(NUMBERS + NODES)} {R.choice(['!==', '==='])} null"
        return [f"{pad}let {g}: i32 = 0;", f"{pad}while (({head}) && {g} < 4) {{", f"{pad}  {g}++;"] + \
            self.block(depth - 1, True, indent + 1) + [pad + "}"]


HEADER = """interface Node { value: i32; next: Node | null; }

function make(length: i32): Node | null {
  let head: Node | null = null;
  for (let i: i32 = 0; i < length; i++) {
    head = { value: i, next: head };
  }
  return head;
}

function maybe(value: i32): i32 | null {
  if (value % 3 === 0) {
    return null;
  }
  return value;
}

function once(action: () => void): void {
  action();
}

function total(start: Node | null): i32 {
  let sum: i32 = 0;
  let steps: i32 = 0;
  for (let node: Node | null = start; node !== null && steps < 20; node = node.next) {
    sum += node.value;
    steps++;
  }
  return sum;
}
""".split("\n")

functions = {}
for index in range(4000):
    f = Function()
    body = ["  let out: number = 0;", "  let a: i32 | null = maybe(p);", "  let b: i32 | null = null;",
            "  let m: Node | null = make(p % 4);", "  let n: Node | null = null;",
            "  const k: i32 | null = maybe(p + 1);", "  const t: Node | null = make(p % 3);"]
    for _ in range(R.randint(2, 6)):
        body += f.statement(3, False, 1)
    functions[f"f{index}"] = [f"export function f{index}(p: i32, q: boolean): number {{"] + body + \
        ["  return out;", "}", ""]


def write():
    lines = list(HEADER)
    owner = [None] * len(lines)
    for name, text in functions.items():
        lines += text
        owner += [name] * len(text)
    text = "\n".join(lines)
    if sys.argv[4:] == ["undefined"]:
        # The same programs with `undefined` in place of `null`.
        text = re.sub(r"next: (\w+) \| null", r"next?: \1", text)
        text = re.sub(r"\bnull\b", "undefined", text)
    open(f"{work}/narrow.ts", "w").write(text)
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
        sys.exit("BUILD FAILED\n" + "\n".join(errors[:10]) + "\n" + done.stderr[-2000:])
    for name in bad:
        del functions[name]
else:
    sys.exit("still rejected after three rounds")
unwraps = sum(1 for t in functions.values() if re.search(r"out = out \* [57] \+ (a|b|m|n|k|t)[;.]|\.value|(a|b)\+\+|(a|b) \+= 1", "\n".join(t)))
json.dump({"names": list(functions), "total": total, "using": unwraps}, open(f"{work}/accepted.json", "w"))
