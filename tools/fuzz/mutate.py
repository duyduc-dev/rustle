"""Damages valid random programs. Whatever tsrs still accepts must compile.

usage: python3 -I mutate.py <program dir> <work dir> <tsrs binary> <count> <file name> <seed> [functions to keep]
"""
import collections
import random
import re
import subprocess
import sys

source_dir, work, tsrs, count = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
R = random.Random(int(sys.argv[6]))
text = open(f"{source_dir}/{sys.argv[5]}").read()
# Keep only the first exported functions of a long program, so that each build is
# quick. Generated functions only call earlier ones.
keep = int(sys.argv[7]) if len(sys.argv) > 7 else 40
starts = [m.start() for m in re.finditer(r"^export function ", text, re.M)]
base = text[: starts[keep]] if len(starts) > keep else text

MUTATIONS = {
    "change a page call": (r"document\.(createElement|getElementById)", lambda m: "document." + R.choice(["createElement", "getElementById", "body", "querySelector"])),
    "use an element differently": (r"\.(textContent|appendChild|addEventListener|item)\b", lambda m: R.choice([".textContent", ".appendChild", ".addEventListener", ".id", "", ".textContent.length", ".appendChild(a).item"])),
    "change an element type": (r"HTMLElement(\[\]| \| null)?", lambda m: R.choice(["HTMLElement", "HTMLElement | null", "HTMLElement[]", "string", "Element", "HTMLElement | string", "HTMLElement | Slot"])),
    "use an element": (r"(?<=[=(] )(a|b|c|d|list|box)\b", lambda m: R.choice(["a", "null", "document", "list[0]", "box", "this", "document.createElement(a)", "a ?? b", "a === 1"])),
    "use another member": (r"\.(textContent|className|id|value|checked|remove|setAttribute|getAttribute|removeAttribute|key)\b", lambda m: R.choice([".textContent", ".className", ".id", ".value", ".checked", ".remove", ".setAttribute", ".getAttribute", ".key", ".type", ".value.length"])),
    "change an event": (r'"(click|input|change)"', lambda m: R.choice(['"click"', '"input"', '"change"', '"keydown"', '"focus"', "x.value"])),
    "give a listener an event": (r"\(\): void => \{", lambda m: R.choice(["(k: KeyboardEvent): void => { x.value = k.key;", "(k: HTMLElement): void => {", "(k: KeyboardEvent, l: i32): void => {"])),
    "change a page type": (r"HTML(Input)?Element|KeyboardEvent", lambda m: R.choice(["HTMLElement", "HTMLInputElement", "KeyboardEvent", "HTMLInputElement | null", "HTMLElement[]"])),
    "damage a conditional": (r" [?:] ", lambda m: R.choice([" ? ", " : ", " ?? ", " "])),
    "wrap in a conditional": (r"(?<=[=(] )\b[a-z]\w*\b(?=[ );.])", lambda m: R.choice([f"(b ? {m.group(0)} : null)", f"({m.group(0)} !== null ? {m.group(0)} : 0)", f"(b ? {m.group(0)} : {m.group(0)})", f"(b ? 1 : {m.group(0)})", f"({m.group(0)} ** 2)", f"Math.max({m.group(0)}, 1)"])),
    "use Math": (r"Math\.\w+", lambda m: R.choice(["Math.abs", "Math.min", "Math.pow", "Math.random", "Math.PI", "Math", "Math.cbrt", "Math.floor"])),
    "use a string method": (r"\.(indexOf|includes|startsWith|split|trim|toUpperCase|toLowerCase|replace|replaceAll|repeat|padStart|padEnd|charCodeAt|slice)\b", lambda m: R.choice([".indexOf", ".split", ".trim", ".toUpperCase", ".replace", ".repeat", ".padStart", ".charCodeAt", ".charAt", ".length", ".join"])),
    "use an array method": (r"\.(indexOf|includes|join|slice|concat|reverse|sort|find|findIndex|filter|map|push)\b", lambda m: R.choice([".indexOf", ".includes", ".join", ".slice", ".concat", ".reverse", ".sort", ".find", ".findIndex", ".splice", ".length", ".pop", ".reduce", ".shift", ".unshift"])),
    "drop a fallback": (r" \?\? null", lambda m: R.choice(["", " ?? 0", " ?? undefined", " ?? list[0]", " ?? null ?? null", " ?? \"\""])),
    "change a callback": (r"\(a: \w+, b: \w+\): \w+", lambda m: R.choice(["(a: number): number", "(a: i32, b: i32): i32", "(a: number, b: number): boolean", "(a: Item, b: Item): number", "(a: number, b: number, c: i32): number", "(): number", "(a: number, b: number): void"])),
    "use another console method": (r"console\.\w+\(", lambda m: "console." + R.choice(["log", "error", "warn", "info", "debug", "trace", "dir", "dirxml", "table", "group", "groupCollapsed", "groupEnd", "time", "timeLog", "timeEnd", "count", "countReset", "assert", "clear", "profile"]) + "("),
    "change console arguments": (r"(?<=console\.\w{3}\()(?=\))|(?<=console\.\w{5}\()(?=\))", lambda m: R.choice(["[]", "true", "false, []", "n > 0, [], null", "a, []", "[], []", "null, [\"x\"]", "b ? [] : []", "[1], b ? [] : [\"a\"]", "s ?? \"a\"", "b ? \"a\" : \"b\", 1", "(): void => {}, []", "console", "...[1]"])),
    "use a number function": (r"\b(Number\.\w+|Number|parseInt|parseFloat|isNaN|isFinite)\b|\.(toFixed|toString)\b", lambda m: R.choice(["Number", "Number.parseInt", "parseInt", "parseFloat", "isNaN", "Number.isInteger", "Number.EPSILON", "Number.MAX_VALUE", "isFinite", "toI32"]) if not m.group(0).startswith(".") else R.choice([".toFixed", ".toString", ".toPrecision", ".length"])),
    "change a top-level variable": (r"(?m)^(const|let) ", lambda m: R.choice(["let ", "const ", "var ", "export const ", "  const ", "const x9: i32 = 1;\nconst "])),
    "move a line": (r"(?m)^(const|let) [^\n]+\n", lambda m: R.choice(["", m.group(0) + m.group(0), "const early: i32 = LIMIT + total;\n" + m.group(0)])),
    "use a bit operator": (r" (\+|-|\*|&|\||\^|<<|>>|>>>|&=|\|=|\?\?=|<<=|\+=) ", lambda m: R.choice([" & ", " | ", " ^ ", " << ", " >> ", " >>> ", " &= ", " |= ", " ??= ", " &&= ", " ||= ", " >>>= ", " += "])),
    "change a loop": (r"\b(while \(|do \{|continue;|break;)", lambda m: R.choice(["while (", "do {", "continue;", "break;", "do { continue; } while ("])),
    "move an optional dot": (r"\?\.|(?<=\w)\.(?=\w)", lambda m: R.choice(["?.", ".", "?.[0].", "?.()."])),
    "use a collection": (r"\b(Map|Set)\b|\.(get|set|add|has|delete|clear|keys|values|size|forEach)\b", lambda m: R.choice(["Map", "Set", "Array"]) if not m.group(0).startswith(".") else R.choice([".get", ".set", ".add", ".has", ".delete", ".clear", ".keys", ".values", ".size", ".forEach", ".entries"])),
    "change type arguments": (r"<(string|i32|number|Tree|Item)(, \w+)?>", lambda m: R.choice(["", "<string>", "<i32, i32>", "<number[], i32>", "<Tree, string>", "<string | null>", "<string, Set<string>>"])),
    "damage a pattern": (r"const \{ [^}]+ \}|const \[\w+, \w+\]|const (\w+) of", lambda m: R.choice(["const { x }", "const { x, ...y }", "const { x = 1 }", "const [a]", "const [a, b]", "let [a, b, c]", "const { a: { b } }", "const {}", "const []", "const item of"])),
    "spread": (r"\.\.\.(\w+)|(?<=\[)(?=\w)|(?<=\{ )(?=\w+:)", lambda m: R.choice(["...", "...base, ", "...n, ", "...words, ", "", "...null, ", "...[], "])),
    "text": (r"\"(on|off|auto|up|down)\"|\b(Mode|Quiet|Direction|string)\b", lambda m: R.choice(['"on"', '"off"', '"auto"', '"up"', '"nope"', "``", "Mode", "Quiet", "string", "Direction", "Mode | null", "Quiet | string", '"on" | "off"', "mode", "null"])),
    "switch": (r"switch \((\w+)\)|case (?=\")|(?<=: )(?=\")", lambda m: R.choice(["switch (mode)", "switch (word)", "switch (chosen)", "switch (device)", "switch (shape.kind)", "case \"zz\": case ", "default: ", "", "mode ?? "])),
    "default": (r"(?<=: i32)(?=[,)])|(?<=: string)(?=[,)])| = (?:\"[^\"]*\"|\d+|\[\]|true|false|null)(?=[,)])", lambda m: R.choice([" = 1", " = \"x\"", "", " = calls", " = first", " = note(\"n\")", " = item", " = this.total", " = STEP", " = (): i32 => 1", " = log.length", "?"])),
    "queries": (r"Array\.from\(|querySelectorAll(<\w+>)?|querySelector\b|flatMap|reduceRight|\.filter|\.map\b|closest(<\w+>)?|\.matches|findLast(Index)?|parentElement", lambda m: R.choice(["Array.from(", "[...", "(", "querySelectorAll", "querySelector<HTMLInputElement>", "querySelectorAll<HTMLElement>", "querySelector", "flatMap", "reduceRight", ".map", ".forEach", "closest", "closest<HTMLInputElement>", "matches", "findLast", "findLastIndex", "parentElement"])),
    "throw": (r"throw new \w+\((?:\"[^\"]*\"|`[^`]*`)?\)|\breturn (?=\w)", lambda m: R.choice(["throw new Error(\"x\")", "throw new RangeError()", "throw new Error(n)", "return ", "throw ", "throw new Account(1); ", "", "break", "throw new Error(`${n}`)"])),
    "events": (r"\"(click|keydown|submit|focus|blur|change|input|keyup|dblclick)\"|\.(key|shiftKey|ctrlKey|repeat|focus|blur)\b|\(event: \w+\)", lambda m: R.choice(['"click"', '"keyup"', '"focus"', '"scroll"', ".key", ".metaKey", ".altKey", ".focus", ".blur", ".target", "(event: KeyboardEvent)", "()", "(event: SubmitEvent)"])),
    "walk": (r"of (\w+)(?:\.entries\(\))?|const \[(\w+), (\w+)\]|\.\.\.(\w+)", lambda m: R.choice(["of text", "of items", "of items.entries()", "of word", "of mode", "of things", "of 5", "const [a, b]", "const c", "...text", "...n", "...items.entries()", "of text.entries()"])),
    "undefined": (r"\bundefined\b|\bnull\b|\?: |\?(?=\.)|: (?=(?:i32|string|Options|Node_)\b)|\?\? [^;,)]+", lambda m: R.choice(["undefined", "null", "?: ", ": ", "", "?", ": ", "?? undefined", "?? null", "?? 0", "| undefined ", "| null "])),
    "print": (r"\n(?=  [a-z])", lambda m: "\n  console.log(" + R.choice(["", "a", "s", "n", "this", "null", "[]", "[null]", "{}", "x, y", "log", "console", "head", "(): void => {}", "a < b", "1 + 2", "b ? a : null", "[a, null]", "new Button()"]) + ");\n"),
    "damage a listener": (r"listen\(|\(\): void => \{", lambda m: R.choice(["a.addEventListener(\"click\", ", "a.addEventListener(b, ", "(x: i32): void => {", "(): i32 => {", m.group(0)])),
    "change a kind": (r'(kind: |kind === |kind !== |case )"(\w+)"', lambda m: m.group(1) + '"' + R.choice(["a", "b", "c", "z", "circle", "square", "dot", "self", "nope", m.group(2)]) + '"'),
    "change a union": (r"type (\w+) = ([\w| ]+);", lambda m: f"type {m.group(1)} = " + R.choice(["A | B", "A", "A | Z | C", "A | A", "number", "A | null", m.group(2) + " | null", m.group(2) + " | Z", m.group(2) + " | number", m.group(1), "B | A | C"]) + ";"),
    "use a type": (r"(?<=: )(AB|ABC|Shape|Circle|Square|Maybe|Selfish|match|Widget|List|Tree|Chain|A|B|C|Z)\b", lambda m: R.choice(["AB", "ABC", "A", "Z", "number", "Missing", "ABC | null", "ABC[]", m.group(1) + " | null", m.group(1) + "[]"])),
    "change a property": (r"\.(n|s|same|kind|f|maybe|u|list|radius|side|head|tail|state|item)\b", lambda m: R.choice([".kind", ".n", ".s", ".same", ".nope", ".radius", ".side", "", ".kind.length"])),
    "damage a switch": (r"\n *(case [^\n:]+:|default:)", lambda m: R.choice(["", m.group(0) + m.group(0), "\n default:", m.group(0) + " break;", m.group(0) + " continue;", m.group(0) + " const zz: i32 = 1;"])),
    "damage a jump": (r"(break|continue);", lambda m: R.choice(["", "break;", "continue;", "return;", 'return "r";', "{ break; }"])),
    "switch on something else": (r"switch \((\w+)\.kind\)", lambda m: R.choice([f"switch ({m.group(1)})", "switch (this.kind)", "switch (x.kind)", "switch (out.kind)", f"switch ({m.group(1)}.n)", f"switch (({m.group(1)}).kind)"])),
    "wrap in a block": (r"switch \(", lambda m: R.choice(["while (false) switch (", "if (true) switch (", "for (let zz: i32 = 0; zz < 1; zz++) switch ("])),
    "drop a return type": (r"\): (number|void|boolean|string|i32) =>", lambda m: R.choice([") =>", "): i32 =>", "): void =>", "): string =>", "): boolean =>"])),
    "change a function type": (r"\(x: number\) => number", lambda m: R.choice(["() => void", "(x: i32) => number", "number", "(x: number) => void", "((x: number) => number) | null", "(() => number)[]"])),
    "call something": (r"\b(a|b|p|s|xs|fs|obj|v\d+|i\d+)\b(?=[ );,])", lambda m: m.group(0) + R.choice(["()", "(1)", ".total()", "[0]()", ".map(twice)", ".forEach(f)"])),
    "use a function": (r"(?<=[(=+] )\b[a-z]\w*\b(?=[);])", lambda m: R.choice(["f", "twice", "fs", "obj.reader", "obj.listener", "this", "((): void => {})", "f === f", "pick", "add"])),
    "assign in a closure": (r"\n(?=    )", lambda m: "\n" + R.choice(["a = null;", "f = twice;", "break;", "return;", "return 1;", "continue;", "fs = [];", "p++;", "const q: () => void = (): void => { q(); };", "let a: () => number = (): number => a();"]) + "\n"),
    "change a callback": (r"xs\.(reduce|forEach|filter|map|some|every|findIndex)\(", lambda m: "xs." + R.choice(["reduce", "forEach", "filter", "map", "some", "every", "findIndex", "find", "sort"]) + "("),
    "damage parameters": (r"\((\w+): number\)(?=:)", lambda m: R.choice(["()", f"({m.group(1)})", f"({m.group(1)}: i32)", f"({m.group(1)}: number, zz: i32)", f"({m.group(1)}: number, zz: i32, q: i32)"])),
    "arrow in a for": (r"i\d+\+\+\) \{", lambda m: R.choice(["xs.forEach((z: number): void => {})) {", m.group(0)])),
    "change a type": (r"\b(number|i32|boolean|void|string)\b", lambda m: R.choice(["number", "i32", "boolean", "void", "string"])),
    "swap a string": (r'"[^"\n]*"', lambda m: R.choice(["1", "true", "f0()", '""', "`x${1}`", "-0"])),
    "change a member": (r"\.(length|slice)\b", lambda m: R.choice([".length", ".slice", ".trim", ".size", ""])),
    "index something": (r"\b(v\d+|a|b|x)\b(?=[ );])", lambda m: m.group(0) + R.choice(["[0]", ".length", ".slice(1)", "[i32]"])),
    "change an object type": (r"(?<=: )(P|C)\b(\[\])?", lambda m: R.choice(["P", "C", "P[]", "number", "Missing", "void"])),
    "rename a member": (r"\.(total|label|vals|other|n|i|s|b|list|m[0-9])\b", lambda m: R.choice([".total", ".label", ".n", ".i", ".missing", ".m0", ".m1()", ".length", ""])),
    "drop a property": (r"\b(n|i|s|b|list): [^,{}]+, ", lambda m: R.choice(["", m.group(0) + m.group(0), "zz: 1, "])),
    "damage a constructor line": (r"\n    this\.(label|other|total) = [^\n]*;", lambda m: R.choice(["", m.group(0).replace("\n    ", "\n    if (true) { ", 1) + " }", m.group(0) + "\n    this.m0();", "\n    return;" + m.group(0), m.group(0).replace(" = ", " += ")])),
    "use this": (r"(?<=[(=] )\b[a-z]\w*\b(?=[);])", lambda m: R.choice(["this", "this.total", "new C()", 'new C("a", 1)', "{}", "{ n: 1 }", "C", "P"])),
    "add readonly or private": (r"\n  (total|label|vals|other)(?=[:])", lambda m: "\n  " + R.choice(["readonly ", "private ", "static "]) + m.group(1)),
    "flip a null check": (r"(!==|===) null", lambda m: R.choice(["!== null", "=== null", "=== 1", "!== undefined", "=== a"])),
    "drop nullability": (r" \| null", lambda m: R.choice(["", " | null | null", " | undefined", " | number"])),
    "add nullability": (r"(?<=: )(number|i32|string|boolean|Node|List)\b(?! \|)", lambda m: m.group(0) + " | null"),
    "remove a guard": (r"if \([^{}]*null[^{}]*\) \{", lambda m: R.choice(["{", "if (true) {", "if (false) {"])),
    "break a fallback": (r" \?\? ", lambda m: R.choice([" || ", " + ", " ?? null ?? ", " === "])),
    "use null": (r"(?<=[=(] )\b[a-z]\w*\b(?=[);])", lambda m: R.choice(["null", "undefined", "head", "n", "x ?? null", "a?.value"])),
    "jump": (r"\n(?=    )", lambda m: "\n" + R.choice(["return null;", "break;", "continue;", "current = null;", "node = null;", "a = null;"]) + "\n"),
    "change an array type": (r"(number|i32|boolean|string)(\[\])+", lambda m: R.choice(["number[]", "i32[]", "string[]", "number", "i32[][]", "void[]"])),
    "swap a bracket": (r"\[[^\[\]\n]*\]", lambda m: R.choice(["[]", '["a"]', "[true]", "[1.5]", "[0][0]", ".length", "[f0()]"])),
    "change an array method": (r"\.(push|pop)\(", lambda m: R.choice([".push(", ".pop(", ".slice(", ".map(", "("])),
    "change a for of": (r" of (\w+)\)", lambda m: R.choice([" of 1)", f" of {m.group(1)}[0])", " of [])", f" in {m.group(1)})"])),
    "delete a return": (r"\n *return [^\n]*;(?=\n)", lambda m: ""),
    "empty a return": (r"return [^;{}]+;", lambda m: "return;"),
    "add a value to return": (r"return;", lambda m: R.choice(["return 1;", "return true;"])),
    "swap a literal": (r"(?<![\w.])\d+(?![\w.])", lambda m: R.choice(["true", "0.5", "-2147483648", "2147483648", "1e999", "f0()"])),
    "swap an operator": (r" (\+|-|\*|/|%|<|===|&&|\|\|) ", lambda m: f" {R.choice(['+', '-', '*', '/', '%', '<', '===', '&&', '||'])} "),
    "endless loop": (r"while \([^{]*\) \{", lambda m: "while (true) {"),
    "insert a jump": (r"\n(?= )", lambda m: "\n" + R.choice(["break;", "continue;", "return;", "while (true) {}", "for (;;) { break; }"]) + "\n"),
    "change a call": (r"\bf(\d+)\(", lambda m: f"f{R.randrange(40)}("),
    "use another name": (r"(?<=[(+*] )\b[a-zA-Z]\w*\b|(?<=\()\b[a-z]\w*\b(?=\))", lambda m: R.choice(["a", "x", "f64", "i32", "v1", "type", "self"])),
    "drop a negation or parens": (r"\(-|\(!", lambda m: "("),
}

results = collections.Counter()
for number in range(count):
    if number % 100 == 0:
        print('at', number, dict(results), flush=True)
    mutated = base
    names = []
    for _ in range(R.choice([1, 1, 1, 2, 3])):
        name = R.choice(list(MUTATIONS))
        pattern, replace = MUTATIONS[name]
        matches = list(re.finditer(pattern, mutated))
        if not matches:
            continue
        m = R.choice(matches)
        mutated = mutated[: m.start()] + replace(m) + mutated[m.end():]
        names.append(name)
    open(f"{work}/m.ts", "w").write(mutated)
    done = subprocess.run([tsrs, "build", "m.ts"], cwd=work, capture_output=True, text=True)
    output = done.stdout + done.stderr
    if done.returncode == 0:
        results["accepted and compiled"] += 1
    elif "wasm-pack failed" in output or "panicked" in output:
        results["BUG"] += 1
        open(f"{work}/bug{number}.ts", "w").write(mutated)
        first = [l for l in output.splitlines() if l.startswith("error") or "panicked" in l][:2]
        print(number, names, first)
        if results["BUG"] >= 5:
            break
    elif re.search(r"m\.ts:\d+:\d+: error:", output):
        results["rejected with a source position"] += 1
    else:
        results["OTHER"] += 1
        print(number, names, output[:300])
print(dict(results))
