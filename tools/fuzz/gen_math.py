"""Random programs full of `? :`, `Math` and `**`, including `-0`, `NaN`,
infinities and narrowing inside conditionals. Wasm must agree with JS. The
functions that Rust computes (`sin`, `log` and so on) are left out: they may
differ in the last digit.

usage: python3 -I gen_math.py <seed> <out dir>
"""
import json
import random
import sys

seed, out = int(sys.argv[1]), sys.argv[2]
R = random.Random(seed)
NUMBERS = ["a", "b", "x", "y"]
INTEGERS = ["i", "j", "k"]
# Nullable variables that an enclosing conditional has checked. Checking one
# again would leave a side that can never run, which tsrs rejects.
CHECKED = set()


def number(depth):
    if depth <= 0 or R.random() < 0.25:
        return R.choice(NUMBERS + NUMBERS + INTEGERS + ["0", "-0", "0.5", "-2.5", "1", "3", "1e300", "Math.PI",
                                                        "(0 / 0)", "(1 / 0)", "(-1 / 0)", "4503599627370497"])
    d = depth - 1
    pick = R.randrange(10)
    if pick == 0:
        # The left side is made a `number`: between two `i32` values, `*` could
        # overflow and `%` could divide by zero, which stops tsrs only.
        return f"(Math.sign(0.5) * {number(d)} {R.choice(['+', '-', '*', '/', '%'])} {number(d)})"
    if pick == 1:
        return f"Math.{R.choice(['floor', 'ceil', 'round', 'trunc', 'sign', 'abs', 'sqrt'])}({number(d)})"
    if pick == 2:
        args = ", ".join(number(d) for _ in range(R.randint(1, 3)))
        return f"Math.{R.choice(['min', 'max'])}({args})"
    if pick == 3:
        return f"Math.pow({number(d)}, {number(d)})"
    if pick == 4:
        return f"(({number(d)}) ** ({number(d)}))"
    if pick in (5, 6):
        return f"({condition(d)} ? {number(d)} : {number(d)})"
    if pick == 7:
        # Narrowed on the side the condition chooses.
        free = [v for v in ["m", "n"] if v not in CHECKED]
        if not free:
            return number(d)
        v = R.choice(free)
        CHECKED.add(v)
        if R.random() < 0.5:
            text = f"({v} !== null ? {v} + {number(d)} : {number(d)})"
        else:
            text = f"({v} === null ? {number(d)} : {v} * 2)"
        CHECKED.discard(v)
        return text
    if pick == 8:
        return f"({integer(d)} + {number(d)})"
    return f"(-(Math.sign(0.5) * {number(d)}))"


def integer(depth):
    """An `i32` that stays small, so that nothing overflows. `+ 0` turns the `-0`
    that JS can give into `0`, which is all an `i32` holds."""
    if depth <= 0 or R.random() < 0.3:
        return R.choice(INTEGERS + INTEGERS + [str(R.randint(-9, 9))])
    d = depth - 1
    pick = R.randrange(6)
    if pick == 0:
        return f"((({integer(d)} {R.choice(['+', '-', '*'])} {integer(d)}) % 97) + 0)"
    if pick == 1:
        return f"Math.abs({integer(d)})"
    if pick == 2:
        args = ", ".join(integer(d) for _ in range(R.randint(1, 3)))
        return f"Math.{R.choice(['min', 'max'])}({args})"
    if pick in (3, 4):
        return f"({condition(d)} ? {integer(d)} : {integer(d)})"
    return f"(({integer(d)} % {R.randint(1, 9)}) + 0)"


def condition(depth):
    if depth <= 0 or R.random() < 0.3:
        return R.choice(["p", "q", f"{R.choice(NUMBERS)} > {R.choice(NUMBERS)}", f"{R.choice(INTEGERS)} < 2",
                         "(m ?? 0) > 0"])
    d = depth - 1
    pick = R.randrange(5)
    if pick == 0:
        return f"({number(d)} {R.choice(['<', '<=', '>', '>=', '===', '!=='])} {number(d)})"
    if pick == 1:
        return f"({condition(d)} {R.choice(['&&', '||'])} {condition(d)})"
    if pick == 2:
        return f"({condition(d)} ? {condition(d)} : {condition(d)})"
    if pick == 3:
        return f"!({condition(d)})"
    return f"({integer(d)} === {integer(d)})"


def statement(indent):
    pad = "  " * indent
    pick = R.randrange(7)
    if pick == 0:
        return [f"{pad}{R.choice(NUMBERS)} = {number(4)};"]
    if pick == 1:
        return [f"{pad}{R.choice(INTEGERS)} = {integer(4)};"]
    if pick == 2:
        return [f"{pad}{R.choice(['m', 'n'])} = {condition(2)} ? {number(2)} : null;"]
    if pick == 3:
        v = R.choice(NUMBERS)
        # `1 / v` tells `0` from `-0`, which print the same.
        return [f"{pad}log += `${{{v}}}/${{1 / {v}}}|`;"]
    if pick == 4:
        return [f"{pad}log += `${{{condition(2)} ? {integer(2)} : {number(2)}}}|`;"]
    if pick == 5 and indent < 3:
        body = []
        for _ in range(R.randint(1, 3)):
            body += statement(indent + 1)
        return [f"{pad}if ({condition(3)}) {{"] + body + [pad + "}"]
    return [f"{pad}{R.choice(NUMBERS)} += {number(3)};"]


text = []
calls = {}
for index in range(120):
    body = ['  let log: string = "";', "  let x: number = a * 0.5;", "  let y: number = b - 1.5;",
            "  let i: i32 = p ? 3 : -4;", "  let j: i32 = 0;", "  let k: i32 = 41;",
            "  let m: number | null = q ? a : null;", "  let n: number | null = q ? null : b;"]
    for _ in range(R.randint(3, 12)):
        body += statement(1)
    body.append("  return `${log}${a} ${b} ${x} ${y} ${i} ${j} ${k} ${m ?? -1} ${n ?? -2}`;")
    text += [f"export function g{index}(a: number, b: number, p: boolean, q: boolean): string {{"] + body + ["}", ""]
    calls[f"g{index}"] = [[0, 1, True, False], [-2.5, 0.5, False, True], [7, -3, True, True],
                          [100.25, 2, False, False]]

open(f"{out}/fuzz.ts", "w").write("\n".join(text))
json.dump({"calls": calls}, open(f"{out}/cases.json", "w"))
