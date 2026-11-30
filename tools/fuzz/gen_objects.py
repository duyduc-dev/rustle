"""Random type-correct tsrs programs, plus an exact JS oracle for each.

The oracle writes every i32 operation through chk(), which throws exactly when
tsrs should stop. usage: python3 -I gen_objects.py <seed> <out dir> [tame]
"""
import json
import random
import sys
from pathlib import Path

seed, out = int(sys.argv[1]), sys.argv[2]
TAME = sys.argv[3:] == ["tame"]
R = random.Random(seed)
NAMES = ["a", "b", "c", "d", "x", "y", "type", "match", "loop", "fn", "self", "None", "Some",
         "mod", "ref", "move", "crate", "Ok", "f64", "i32", "bool", "main", "drop"]
TYPES = ["number", "i32", "boolean", "string"]
# Written the same way in TS and JS.
TEXTS = ['""', '"a"', '"ab"', '"xyz"', '"é"', '"😀"', '"\\uD800"', '"\\uDC00z"', '"\\uFFFD"', '"\\n"', '"12"', '`t`']


def pick(*weighted):
    total = sum(w for w, _ in weighted)
    n = R.random() * total
    for w, f in weighted:
        n -= w
        if n <= 0:
            return f()
    return weighted[-1][1]()


class Fn:
    def __init__(self, name, params, ret):
        self.name, self.params, self.ret = name, params, ret


leaf_functions = []
ARRAYS = ["number[]", "i32[]", "string[]", "boolean[]", "i32[][]", "P[]", "C[]"]
OBJECTS = ["P", "C"]
FIELDS = {
    "P": [("n", "number"), ("i", "i32"), ("s", "string"), ("b", "boolean"), ("list", "i32[]")],
    "C": [("total", "i32"), ("label", "string"), ("vals", "number[]"), ("other", "P")],
}
methods = []


def takes_array(f):
    # An object may hold arrays too.
    return any(t.endswith("[]") or t in OBJECTS for _, t in f.params)


class Gen:
    def __init__(self, may_call):
        self.scopes = [[]]  # (name, type, assignable)
        self.may_call = may_call
        self.counter = 0
        self.banned = set()
        # Inside `for ... of`, nothing may grow an array, or the loop might not end.
        self.no_grow = 0
        self.no_methods = False
        self.no_new = False

    def visible(self, ty, assignable=False):
        seen, result = set(), []
        for scope in reversed(self.scopes):
            for name, t, can in reversed(scope):
                if name in seen:
                    continue
                seen.add(name)
                if t == ty and name not in self.banned and (can or not assignable):
                    result.append(name)
        return result

    # Every expression is a pair (tsrs source, oracle JS).
    def lit(self, text):
        return (text, f"({text})")

    def int_lit(self):
        return self.lit(R.choice(["0", "1", "2", "3", "7", "-1", "-5", "10", "100000",
                                  "2147483647", "-2147483648"]) if R.random() < 0.3 and not TAME
                        else str(R.randint(-9, 9)))

    def num_lit(self):
        big = ["1", "3"] if TAME else ["1e21", "3000000000"]
        return self.lit(R.choice(["0", "1", "2", "0.5", "-1.5", "-0", "10"] + big))

    def binary(self, op, left, right, checked=False):
        ts = f"({left[0]} {op} {right[0]})"
        js = f"({left[1]} {op} {right[1]})"
        if checked and op == "%":
            js = f"rem({left[1]}, {right[1]})"
            return (ts, js)
        return (ts, f"chk{js}" if checked else js)

    def call(self, ret, depth):
        options = [f for f in leaf_functions if f.ret == ret and f.name not in self.shadowed()
                   and not (self.no_grow and takes_array(f))]
        if not (self.may_call and options):
            return None
        f = R.choice(options)
        args = [self.value(t, depth - 1) for _, t in f.params]
        return (f"{f.name}({', '.join(a[0] for a in args)})",
                f"{f.name}({', '.join(a[1] for a in args)})")

    def shadowed(self):
        return {name for scope in self.scopes for name, _, _ in scope}

    def text(self, depth):
        """A string. At most one operand holds string variables, so that strings
        grow slowly instead of doubling."""
        variables = self.visible("string")
        if depth <= 0 or R.random() < 0.3:
            if variables and R.random() < 0.75:
                name = R.choice(variables)
                return (name, name)
            return self.lit(R.choice(TEXTS))

        def other():
            return pick((2, lambda: self.numeric(depth - 1)), (1, lambda: self.boolean(depth - 1)),
                        (2, lambda: self.lit(R.choice(TEXTS))))

        def concat():
            a, b = self.text(depth - 1), other()
            if R.random() < 0.5:
                a, b = b, a
                if not (a[0].startswith('"') or b[0].startswith('"')):
                    return self.binary("+", b, a)
            return self.binary("+", a, b)

        def template():
            a, b = self.text(depth - 1), other()
            return (f"`<${{{a[0]}}}|${{{b[0]}}}>`", f"`<${{{a[1]}}}|${{{b[1]}}}>`")

        def slice_():
            s = self.text(depth - 1)
            bounds = [self.bound(depth - 1) for _ in range(R.randint(0, 2))]
            return (f"{s[0]}.slice({', '.join(b[0] for b in bounds)})",
                    f"{s[1]}.slice({', '.join(b[1] for b in bounds)})")

        def index():
            s = self.text(depth - 1)
            i = self.lit(str(R.choice([0, 0, 0, 1, 2]))) if R.random() < 0.8 else self.numeric(1)
            return (f"{s[0]}[{i[0]}]", f"at({s[1]}, {i[1]})")

        return pick((3, concat), (2, template), (2, slice_), (1, index),
                    (3, lambda: self.element("string", depth) or concat()),
                    (1, lambda: self.call("string", depth) or concat()))

    # ----- arrays -----

    def array(self, ty, depth):
        variables = self.visible(ty)
        element = ty[:-2]

        def literal():
            n = R.choice([0, 1, 2, 3])
            items = [self.value(element, depth - 1) for _ in range(n)]
            return (f"[{', '.join(i[0] for i in items)}]", f"[{', '.join(i[1] for i in items)}]")

        if variables and R.random() < 0.65:
            name = R.choice(variables)
            return (name, name)
        if depth > 0:
            nested = self.element(ty, depth) if R.random() < 0.3 else None
            return nested or (R.random() < 0.7 and literal()) or self.call(ty, depth) or literal()
        return literal()

    def index_of(self, name, depth):
        return pick((5, lambda: self.lit(str(R.choice([0, 0, 0, 1, 2])))),
                    (2, lambda: (f"({name}.length - 1)", f"chk({name}.length - 1)")),
                    (1, lambda: self.numeric(1) if depth > 0 else self.lit("0")))

    def element(self, ty, depth):
        """A `ty` read from an array or an object, or returned by a method."""
        sources = [self.array_element, self.field, self.method_call]
        R.shuffle(sources)
        for source in sources:
            found = source(ty, depth)
            if found:
                return found
        return None

    def objects(self, owner):
        return self.visible(owner)

    def field(self, ty, depth):
        options = [(o, f) for owner in OBJECTS for o in self.objects(owner)
                   for f, t in FIELDS[owner] if t == ty]
        if not options:
            return None
        o, f = R.choice(options)
        return (f"{o}.{f}", f"{o}.{f}")

    def method_call(self, ty, depth):
        # Methods may change arrays, so they wait outside `for ... of`.
        if self.no_methods or self.no_grow or depth <= 0:
            return None
        receivers = self.objects("C")
        options = [m for m in methods if m.ret == ty]
        if not receivers or not options:
            return None
        o, m = R.choice(receivers), R.choice(options)
        args = [self.value(t, depth - 1) for _, t in m.params]
        return (f"{o}.{m.name}({', '.join(a[0] for a in args)})",
                f"{o}.{m.name}({', '.join(a[1] for a in args)})")

    def object(self, ty, depth):
        variables = self.visible(ty)
        if variables and R.random() < 0.6:
            return (R.choice(variables), None) if False else (lambda n: (n, n))(R.choice(variables))
        if depth > 0 and R.random() < 0.35:
            found = self.element(ty, depth - 1) or self.call(ty, depth - 1)
            if found:
                return found
        if ty == "P":
            fields = list(FIELDS["P"])
            R.shuffle(fields)  # the order written is the order evaluated
            values = [(f, self.value(t, depth - 1)) for f, t in fields]
            return ("{ " + ", ".join(f"{f}: {v[0]}" for f, v in values) + " }",
                    "({ " + ", ".join(f"{f}: {v[1]}" for f, v in values) + " })")
        if self.no_new:
            if variables:
                name = R.choice(variables)
                return (name, name)
            raise Retry()
        a, b = self.value("string", depth - 1), self.value("i32", depth - 1)
        return (f"new C({a[0]}, {b[0]})", f"new C({a[1]}, {b[1]})")

    def field_statement(self, in_loop):
        options = [(o, f, t) for owner in OBJECTS for o in self.objects(owner) for f, t in FIELDS[owner]]
        if not options:
            return self.declare(self.fresh(), "P", 2)
        o, f, ty = R.choice(options)
        target = f"{o}.{f}"
        if ty.endswith("[]") and R.random() < 0.6:
            if R.random() < 0.3 or self.no_grow:
                return [(f"{target}.pop();", f"{target}.pop();")]
            v = self.value(ty[:-2], 2)
            return [(f"{target}.push({v[0]});", f"{target}.push({v[1]});")]
        if ty in ("number", "i32", "string") and R.random() < 0.65:
            if ty == "string":
                v = self.lit(R.choice(TEXTS)) if in_loop or R.random() < 0.6 else self.numeric(2)
                return [(f"{target} += {v[0]};", f'updf({o}, "{f}", (o) => o + {v[1]});')]
            if R.random() < 0.25:
                op = R.choice(["++", "--"])
                body = f"o {op[0]} 1"
                body = f"chk({body})" if ty == "i32" else body
                return [(f"{target}{op};", f'updf({o}, "{f}", (o) => {body});')]
            if ty == "i32":
                op = R.choice(["+", "-", "*", "%"])
                v = self.value("i32", 2)
                body = f"rem(o, {v[1]})" if op == "%" else f"chk(o {op} {v[1]})"
            else:
                op = R.choice(["+", "-", "*", "/", "%"])
                v = self.numeric(2)
                body = f"o {op} {v[1]}"
            return [(f"{target} {op}= {v[0]};", f'updf({o}, "{f}", (o) => {body});')]
        if ty == "string" and in_loop:
            v = self.lit(R.choice(TEXTS))
        else:
            v = self.value(ty, 2)
        return [(f"{target} = {v[0]};", f"{target} = {v[1]};")]

    def method_statement(self):
        made = None
        for ty in R.sample(["void", "number", "i32", "string", "boolean"], 5):
            made = self.method_call(ty, 2)
            if made:
                return [(made[0] + ";", made[1] + ";")]
        return self.declare(self.fresh(), "C", 2)

    def array_element(self, ty, depth):
        """Reading `a[i]` or `a.pop()` that gives a `ty`, if such an array exists."""
        arrays = self.visible(ty + "[]")
        if not arrays:
            return None
        name = R.choice(arrays)
        if R.random() < 0.15:
            return (f"{name}.pop()", f"popv({name})")
        i = self.index_of(name, depth - 1)
        return (f"{name}[{i[0]}]", f"at({name}, {i[1]})")

    def any_array(self):
        options = [(n, t) for t in ARRAYS for n in self.visible(t)]
        return R.choice(options) if options else None

    def element_statement(self, in_loop):
        found = self.any_array()
        if not found:
            return self.declare(self.fresh(), R.choice(ARRAYS), 2)
        name, ty = found
        element = ty[:-2]
        form = R.choice(["set", "set", "compound", "compound", "compound", "push", "push", "pop"])
        if form == "pop":
            return [(f"{name}.pop();", f"{name}.pop();")]
        if form == "push":
            if self.no_grow:
                return [(f"{name}.pop();", f"{name}.pop();")]
            v = self.value(element, 2)
            return [(f"{name}.push({v[0]});", f"{name}.push({v[1]});")]
        i = self.index_of(name, 1)
        if form == "compound" and element in ("number", "i32", "string"):
            if element == "string":
                v = self.lit(R.choice(TEXTS)) if in_loop or R.random() < 0.6 else self.numeric(2)
                return [(f"{name}[{i[0]}] += {v[0]};", f"upd({name}, {i[1]}, (o) => o + {v[1]});")]
            if R.random() < 0.25:
                op = R.choice(["++", "--"])
                body = f"o {op[0]} 1"
                body = f"chk({body})" if element == "i32" else body
                return [(f"{name}[{i[0]}]{op};", f"upd({name}, {i[1]}, (o) => {body});")]
            if element == "i32":
                op = R.choice(["+", "-", "*", "%"])
                v = self.value("i32", 2)
                body = f"rem(o, {v[1]})" if op == "%" else f"chk(o {op} {v[1]})"
            else:
                op = R.choice(["+", "-", "*", "/", "%"])
                v = self.numeric(2)
                body = f"o {op} {v[1]}"
            return [(f"{name}[{i[0]}] {op}= {v[0]};", f"upd({name}, {i[1]}, (o) => {body});")]
        v = self.value(element, 2)
        return [(f"{name}[{i[0]}] = {v[0]};", f"setv({name}, {i[1]}, {v[1]});")]

    def for_of(self, depth, ret):
        found = self.any_array()
        if not found:
            return self.declare(self.fresh(), R.choice(ARRAYS), 2)
        name, ty = found
        item = R.choice([self.fresh(), R.choice([n for n in NAMES if n != name])])
        kind = R.choice(["const", "let"])
        self.scopes.append([(item, ty[:-2], kind == "let")])
        self.no_grow += 1
        # The list may not mention the loop variable's name.
        body = self.block(depth, True, ret)
        self.no_grow -= 1
        self.scopes.pop()
        return self.wrap(f"for ({kind} {item} of {name})", f"for ({kind} {item} of {name})", body)

    def bound(self, depth):
        if R.random() < 0.6:
            return self.lit(str(R.randint(-4, 5)))
        return self.numeric(depth)

    def i32(self, depth):
        """An i32 expression that is not made of literals only."""
        variables = self.visible("i32")
        if depth <= 0 or R.random() < 0.3:
            if variables:
                name = R.choice(variables)
                return (name, name)
            number = self.strict(0)
            return (f"toI32({number[0]})", f"toI32({number[1]})")
        if R.random() < 0.15:
            found = self.element("i32", depth)
            if found:
                return found

        def arithmetic():
            op = R.choice(["+", "-", "+", "-"] if TAME and R.random() < 0.7 else ["+", "-", "*", "%"])
            a = self.i32(depth - 1)
            b = self.i32(depth - 1) if R.random() < 0.6 else self.int_lit()
            if R.random() < 0.5:
                a, b = b, a
            return self.binary(op, a, b, checked=True)

        def negate():
            a = self.i32(depth - 1)
            return (f"(-{a[0]})", f"chk(-{a[1]})")

        def convert():
            a = self.numeric(depth - 1)
            return (f"toI32({a[0]})", f"toI32({a[1]})")

        def length():
            s = self.text(depth - 1)
            # `"a".length` is fine too: it is not a literal.
            return (f"({s[0]}).length", f"({s[1]}).length")

        def array_length():
            found = self.any_array()
            if not found:
                return length()
            return (f"{found[0]}.length", f"{found[0]}.length")

        def push_value():
            found = self.any_array()
            if not found or self.no_grow:
                return length()
            v = self.value(found[1][:-2], depth - 1)
            return (f"{found[0]}.push({v[0]})", f"{found[0]}.push({v[1]})")

        def element():
            return self.element("i32", depth) or array_length()

        return pick((6, arithmetic), (1, negate), (1, convert), (2, length), (2, array_length),
                    (1, push_value), (3, element),
                    (1, lambda: self.call("i32", depth) or arithmetic()))

    def strict(self, depth):
        """A `number` expression that is certainly not i32 and not constant."""
        variables = self.visible("number")
        if depth <= 0 or R.random() < 0.3:
            if variables:
                name = R.choice(variables)
                return (name, name)
            return self.binary("/", self.num_lit(), self.num_lit())

        def arithmetic():
            op = R.choice(["+", "-", "*", "%"])
            a = self.strict(depth - 1)
            b = self.numeric(depth - 1)
            if R.random() < 0.5:
                a, b = b, a
            return self.binary(op, a, b)

        def divide():
            return self.binary("/", self.numeric(depth - 1), self.numeric(depth - 1))

        def negate():
            a = self.strict(depth - 1)
            return (f"(-{a[0]})", f"(-{a[1]})")

        return pick((4, arithmetic), (2, divide), (1, negate),
                    (3, lambda: self.element("number", depth) or divide()),
                    (1, lambda: self.call("number", depth) or divide()))

    def numeric(self, depth):
        return pick((3, lambda: self.strict(depth)), (2, lambda: self.i32(depth)),
                    (1, self.num_lit))

    def boolean(self, depth):
        variables = self.visible("boolean")
        if depth <= 0 or R.random() < 0.2:
            if variables and R.random() < 0.7:
                name = R.choice(variables)
                return (name, name)
            return self.lit(R.choice(["true", "false"]))

        def compare():
            if R.random() < 0.15:
                for owner in R.sample(OBJECTS, 2):
                    found = self.visible(owner)
                    if found:
                        a, b = R.choice(found), R.choice(found)
                        return self.binary(R.choice(["===", "!=="]), (a, a), (b, b))
            if R.random() < 0.25:
                return self.binary(R.choice(["===", "!=="]), self.text(depth - 1), self.text(depth - 1))
            op = R.choice(["<", "<=", ">", ">=", "===", "!=="])
            return self.binary(op, self.numeric(depth - 1), self.numeric(depth - 1))

        def logic():
            op = R.choice(["&&", "||", "===", "!=="])
            return self.binary(op, self.boolean(depth - 1), self.boolean(depth - 1))

        def negate():
            a = self.boolean(depth - 1)
            return (f"(!{a[0]})", f"(!{a[1]})")

        return pick((5, compare), (2, logic), (1, negate),
                    (2, lambda: self.element("boolean", depth) or compare()),
                    (1, lambda: self.call("boolean", depth) or compare()))

    def value(self, ty, depth):
        if ty == "number":
            return self.numeric(depth)
        if ty == "i32":
            return self.i32(depth) if R.random() < 0.8 else self.int_lit()
        if ty == "string":
            return self.text(depth)
        if ty.endswith("[]"):
            return self.array(ty, depth)
        if ty in OBJECTS:
            return self.object(ty, depth)
        return self.boolean(depth)

    # ----- statements: lists of (ts, js) lines -----

    def declare(self, name, ty, depth):
        self.banned.add(name)  # the initial value may not mention the new name
        value = self.value(ty, depth)
        self.banned.discard(name)
        mutable = R.random() < 0.8
        self.scopes[-1].append((name, ty, mutable))
        kw = "let" if mutable else "const"
        return [(f"{kw} {name}: {ty} = {value[0]};", f"{kw} {name} = {value[1]};")]

    def fresh(self):
        self.counter += 1
        return f"v{self.counter}"

    def assign(self, in_loop=False):
        choices = [(n, t) for t in TYPES + ARRAYS + OBJECTS for n in self.visible(t, assignable=True)]
        if not choices:
            return self.declare(self.fresh(), R.choice(TYPES), 2)
        name, ty = R.choice(choices)
        if ty == "string":
            # Only literals and numbers are added, so loops cannot blow up.
            v = self.lit(R.choice(TEXTS)) if R.random() < 0.6 or in_loop else self.numeric(2)
            form = R.choice(["append", "self", "set"])
            if form == "append":
                return [(f"{name} += {v[0]};", f"{name} += {v[1]};")]
            if form == "self":
                return [(f"{name} = {name} + {v[0]};", f"{name} = {name} + {v[1]};")]
            if not in_loop:
                self.banned.add(name)
                v = self.text(2)
                self.banned.discard(name)
            return [(f"{name} = {v[0]};", f"{name} = {v[1]};")]
        if ty == "boolean" or ty.endswith("[]") or ty in OBJECTS or R.random() < 0.3:
            v = self.value(ty, 2)
            return [(f"{name} = {v[0]};", f"{name} = {v[1]};")]
        if R.random() < 0.2:
            op = R.choice(["++", "--"])
            plain = f"{name} {op[0]} 1"
            return [(f"{name}{op};", f"{name} = chk({plain});" if ty == "i32" else f"{name}{op};")]
        if ty == "i32":
            op = R.choice(["+", "-", "*", "%"])
            v = self.value("i32", 2)
            js = f"rem({name}, {v[1]})" if op == "%" else f"chk({name} {op} {v[1]})"
            return [(f"{name} {op}= {v[0]};", f"{name} = {js};")]
        op = R.choice(["+", "-", "*", "/", "%"])
        v = self.numeric(2)
        return [(f"{name} {op}= {v[0]};", f"{name} {op}= {v[1]};")]

    def block(self, depth, in_loop, ret, first=None):
        self.scopes.append([])
        lines = list(first() if first else [])
        for _ in range(R.randint(1, 4)):
            lines += self.statement(depth - 1, in_loop, ret)
        self.scopes.pop()
        return [("  " + a, "  " + b) for a, b in lines]

    def wrap(self, head_ts, head_js, body):
        return [(head_ts + " {", head_js + " {")] + body + [("}", "}")]

    def statement(self, depth, in_loop, ret):
        def declare():
            return self.declare(self.fresh(), R.choice(TYPES), 3)

        def branch():
            c = self.boolean(3)
            lines = self.wrap(f"if ({c[0]})", f"if ({c[1]})", self.block(depth, in_loop, ret))
            if R.random() < 0.5:
                lines[-1:] = self.wrap("} else", "} else", self.block(depth, in_loop, ret))
            return lines

        def for_loop():
            k = R.choice([self.fresh(), R.choice(NAMES)])
            bound = R.randint(0, 4)
            self.scopes.append([(k, "i32", False)])
            shadow = None
            if R.random() < 0.25:
                shadow = lambda: self.declare(k, R.choice(TYPES), 2)
            body = self.block(depth, True, ret, shadow)
            self.scopes.pop()
            return self.wrap(f"for (let {k}: i32 = 0; {k} < {bound}; {k}++)",
                             f"for (let {k} = 0; {k} < {bound}; {k}++)", body)

        def while_loop():
            # The counter is advanced first, so `continue` cannot loop forever.
            w = self.fresh()
            self.scopes[-1].append((w, "i32", False))
            head = f"while ({w} < {R.randint(0, 4)})"
            step = [(f"  {w}++;", f"  {w} = chk({w} + 1);")]
            body = self.block(depth, True, ret)
            return [(f"let {w}: i32 = 0;", f"let {w} = 0;")] + self.wrap(head, head, step + body)

        def inner_block():
            name = R.choice(NAMES)
            return [("{", "{")] + self.block(depth, in_loop, ret,
                    lambda: self.declare(name, R.choice(TYPES), 2)) + [("}", "}")]

        def jump():
            word = R.choice(["break", "continue"])
            c = self.boolean(2)
            return [(f"if ({c[0]}) {{ {word}; }}", f"if ({c[1]}) {{ {word}; }}")]

        def early_return():
            c = self.boolean(2)
            if ret == "void":
                return [(f"if ({c[0]}) {{ return; }}", f"if ({c[1]}) {{ return; }}")]
            v = self.value(ret, 2)
            return [(f"if ({c[0]}) {{ return {v[0]}; }}", f"if ({c[1]}) {{ return {v[1]}; }}")]

        def call_statement():
            made = self.call(R.choice(TYPES + ["void"]), 2)
            return [(made[0] + ";", made[1] + ";")] if made else declare()

        choices = [(4, declare), (6, lambda: self.assign(in_loop)), (1, early_return), (1, call_statement),
                   (8, lambda: self.element_statement(in_loop)),
                   (3, lambda: self.declare(self.fresh(), R.choice(ARRAYS), 2)),
                   (3, lambda: self.declare(self.fresh(), R.choice(OBJECTS), 2)),
                   (10, lambda: self.field_statement(in_loop)),
                   (0 if self.no_methods else 4, lambda: self.method_statement())]
        if depth > 0:
            choices += [(2, branch), (2, for_loop), (1, while_loop), (1, inner_block),
                        (3, lambda: self.for_of(depth, ret))]
        if in_loop:
            choices += [(2, jump)]
        return pick(*choices)


def function(index, may_call, helper=False):
    """A `helper` takes arrays, so it cannot be exported."""
    g = Gen(may_call)
    name = f"g{index}" if helper else f"f{index}"
    params = []
    for n in R.sample(NAMES, R.randint(1, 3) if helper else R.randint(0, 3)):
        t = R.choice(ARRAYS + OBJECTS if helper and R.random() < 0.8 else TYPES)
        params.append((n, t))
        g.scopes[0].append((n, t, True))
    ret = R.choice(TYPES + (ARRAYS + OBJECTS if helper else []) + ["void"])
    body = []
    for _ in range(R.randint(1, 6)):
        body += g.statement(3, False, ret)
    if ret != "void":
        v = g.value(ret, 3)
        body.append((f"return {v[0]};", f"return {v[1]};"))
    export = "" if helper else "export "
    ts = [f"{export}function {name}({', '.join(f'{n}: {t}' for n, t in params)}): {ret} {{"]
    js = [f"{export}function {name}({', '.join(n for n, _ in params)}) {{"]
    ts += ["  " + a for a, _ in body] + ["}", ""]
    js += ["  " + b for _, b in body] + ["}", ""]
    return Fn(name, params, ret), ts, js


class Retry(Exception):
    pass


def block_of(g, ret, count):
    body = []
    for _ in range(count):
        body += g.statement(2, False, ret)
    return body


def class_source():
    """`interface P` and `class C` with random methods."""
    ts = ["interface P { " + " ".join(f"{f}: {t};" for f, t in FIELDS["P"]) + " }", ""]
    ts += ["class C {", "  total: i32 = 0;", "  label: string;", "  vals: number[] = [];", "  other: P;", ""]
    js = ["class C {", "  total = 0;", "  label;", "  vals = [];", "  other;", ""]
    g = Gen(may_call=False)
    g.no_methods = g.no_new = True
    g.scopes[0] += [("name", "string", True), ("start", "i32", True)]
    p = g.object("P", 2)
    g.scopes[0].append(("this", "C", False))
    rest = block_of(g, "void", R.randint(0, 3))
    body = [("this.label = name;", "this.label = name;"), (f"this.other = {p[0]};", f"this.other = {p[1]};"),
            ("this.total = start;", "this.total = start;")] + [x for x in rest if "return" not in x[0]]
    ts += ["  constructor(name: string, start: i32) {"] + ["    " + a for a, _ in body] + ["  }"]
    js += ["  constructor(name, start) {"] + ["    " + b for _, b in body] + ["  }"]
    made = []
    for k in range(10):
        g = Gen(may_call=True)
        g.no_methods = True
        params = [(n, R.choice(TYPES + ["P", "i32[]"])) for n in R.sample(NAMES, R.randint(0, 2))]
        g.scopes[0] += [(n, t, True) for n, t in params]
        g.scopes[0].append(("this", "C", False))
        ret = R.choice(TYPES + ["void", "void"])
        body = block_of(g, ret, R.randint(1, 4))
        if ret != "void":
            v = g.value(ret, 2)
            body.append((f"return {v[0]};", f"return {v[1]};"))
        name = f"m{k}"
        ts += [f"  {name}({', '.join(f'{n}: {t}' for n, t in params)}): {ret} {{"] + ["    " + a for a, _ in body] + ["  }"]
        js += [f"  {name}({', '.join(n for n, _ in params)}) {{"] + ["    " + b for _, b in body] + ["  }"]
        made.append(Fn(name, params, ret))
    methods.extend(made)
    return ts + ["}", ""], js + ["}", ""]


helpers = []
ts_all = []
js_all = [
    'import "REPO/types/tsrs-runtime.mjs";',
    "function chk(v) {",
    "  if (!(v >= -2147483648 && v <= 2147483647)) throw new RangeError('i32');",
    "  return v + 0;",
    "}",
    "function at(s, i) {",
    "  if (!(Number.isInteger(i) && i >= 0 && i < s.length)) throw new RangeError('index');",
    "  return s[i];",
    "}",
    "function setv(a, i, v) {",
    "  at(a, i);",
    "  a[i] = v;",
    "}",
    "function upd(a, i, f) {",
    "  setv(a, i, f(at(a, i)));",
    "}",
    "function updf(o, f, change) {",
    "  o[f] = change(o[f]);",
    "}",
    "function popv(a) {",
    "  if (a.length === 0) throw new RangeError('pop');",
    "  return a.pop();",
    "}",
    "function rem(a, b) {",
    "  if (a === -2147483648 && b === -1) throw new RangeError('i32 rem');",
    "  return chk(a % b);",
    "}",
    "",
]
cases = []


def attempt(make):
    while True:
        try:
            return make()
        except Retry:
            pass


for index in range(20):
    f, ts, js = attempt(lambda: function(index, may_call=False, helper=True))
    helpers.append(f)
    ts_all += ts
    js_all += js
for index in range(160):
    leaf = index < 25
    if index == 25:
        # Methods may call the first leaf functions, which use no methods.
        ts, js = attempt(class_source)
        ts_all += ts
        js_all += js
        leaf_functions.extend(helpers)
    f, ts, js = attempt(lambda: function(index, may_call=not leaf))
    if leaf:
        leaf_functions.append(f)
    ts_all += ts
    js_all += js
    for _ in range(12):
        args = []
        for _, t in f.params:
            if t == "string":
                args.append(R.choice(["", "a", "abc", "\U0001F600", "a\ud800", "\udc00", "\ufffd", "hello world", "\n\t"]))
            elif t == "boolean":
                args.append(R.random() < 0.5)
            elif t == "i32":
                if TAME:
                    args.append(R.randint(-9, 9))
                else:
                    args.append(R.choice([0, 1, -1, 2, 7, -8, 100, 46341, 2147483647, -2147483648])
                                if R.random() < 0.96 else R.choice([2.5, 3000000000, "NaN"]))
            else:
                args.append(R.choice([0, 1, -1, 2.5, -7, 3] if TAME else
                                     [0, 1, -1, 2.5, -7, 1e9, 3000000000, "NaN", "Infinity"]))
        cases.append({"fn": f.name, "args": args, "types": [t for _, t in f.params]})

open(f"{out}/fuzz.ts", "w").write("\n".join(ts_all))
open(f"{out}/oracle.mjs", "w").write(
    "\n".join(js_all).replace("REPO", str(Path(__file__).resolve().parents[2])))
json.dump(cases, open(f"{out}/cases.json", "w"))  # ASCII escapes keep lone surrogates
