"""Random programs that change the page in a tangle of ways: text written, added
and read through several handles to the same elements, elements moved, removed,
found and clicked, attributes and inputs changed. Wasm must leave the same page
as JS and return the same results. This mainly attacks the delayed writing of
`textContent`.

usage: python3 -I gen_dom.py <seed> <out dir>
"""
import json
import random
import sys

seed, out = int(sys.argv[1]), sys.argv[2]
R = random.Random(seed)
HOSTS = ["h0", "h1", "h2", "n0", "n1"]
VARS = ["a", "b", "c", "d"]
INPUTS = ["x", "y"]
ATTRIBUTES = ["title", "data-a", "id", "class", "type"]

HEADER = """// Shows in what order listeners ran among the other statements.
let ticks: i32 = 0;

function find(id: string): HTMLElement {
  return document.getElementById(id) ?? document.createElement("s");
}

function bang(element: HTMLElement): string {
  element.textContent = "!";
  return "?";
}
"""


def element():
    return R.choice(VARS + VARS + INPUTS + ["list[0]", "list[1]", "box.item", f'find("{R.choice(HOSTS)}")'])


def attribute_value(name):
    if name == "id":
        return f'"{R.choice(HOSTS + [""])}"'
    if name == "type":
        return f'"{R.choice(["text", "checkbox", "number"])}"'
    return value(0)


def value(depth=1):
    choices = [f'"{R.choice(["", "x", "yy", " ", "<i>"])}"', "`n${n}`", f'"{R.randint(0, 9)}"']
    if depth > 0:
        choices += [f"{element()}.textContent", f"bang({element()})", f"{value(0)} + {element()}.textContent",
                    f"{element()}.textContent.slice(0, 3)", f"{element()}.className", f"{element()}.id",
                    f'({element()}.getAttribute("{R.choice(ATTRIBUTES)}") ?? "-")', f"{R.choice(INPUTS)}.value"]
    return R.choice(choices)


def page_statement(pad):
    """Attributes, removal, inputs and the focus."""
    pick = R.randrange(18)
    name = R.choice(ATTRIBUTES)
    if pick == 0:
        return [f"{pad}{element()}.remove();"]
    if pick == 1:
        return [f'{pad}{element()}.setAttribute("{name}", {attribute_value(name)});']
    if pick == 2:
        return [f'{pad}{element()}.removeAttribute("{name}");']
    if pick == 3:
        return [f"{pad}{element()}.className {R.choice(['=', '+='])} {value()};"]
    if pick == 4:
        return [f"{pad}{element()}.id = {attribute_value('id')};"]
    if pick == 5:
        # A number input drops what is not a number: the same in both.
        return [f"{pad}{R.choice(INPUTS)}.value {R.choice(['=', '+='])} {value()};"]
    if pick == 6:
        v = R.choice(INPUTS)
        return [f"{pad}{v}.checked = {R.choice([f'!{v}.checked', 'true', 'false'])};"]
    if pick == 7:
        v = R.choice(INPUTS)
        return [f"{pad}log += `${{{v}.value}},${{{v}.checked}}|`;"]
    if pick == 8:
        return [f'{pad}find("stage").appendChild({R.choice(INPUTS)});']
    if pick == 9:
        # Inside an element whose text is written, which then removes it. The
        # elements found by id never move, so none can be inside an input.
        host = R.choice(["h0", "h1", "h2"])
        return [f'{pad}find("{host}").appendChild({R.choice(INPUTS)});']
    if pick in (10, 11):
        v = R.choice(INPUTS)
        return [f"{pad}{v}.{R.choice(['focus', 'focus', 'blur'])}();"]
    if pick == 12:
        return [f"{pad}ticks++;"]
    if pick == 13:
        return [f"{pad}log += `${{ticks}}|`;"]
    if pick >= 15:
        # The focus is removed by a write, with something to do right after it:
        # the listeners must already have run.
        v = R.choice(INPUTS)
        host = R.choice(["h0", "h1", "h2"])
        return [f'{pad}find("{host}").appendChild({v});',
                f'{pad}{v}.addEventListener("blur", (): void => {{ ticks += 10; }});', f"{pad}{v}.focus();",
                f'{pad}find("{host}").textContent = {value(0)};', f"{pad}ticks++;",
                f"{pad}log += `${{ticks}}|`;"]
    v = R.choice(INPUTS)
    event = R.choice(["change", "input", "click", "blur", "blur", "focus"])
    checkbox = [f'{pad}{v}.setAttribute("type", "checkbox");'] if event in ("change", "input", "click") else []
    return checkbox + [f'{pad}find("{R.choice(["stage", "h1", "h2"])}").appendChild({v});',
                       f'{pad}{v}.addEventListener("{event}", (): void => {{', f"{pad}  ticks++;",
                       f"{pad}  {element()}.textContent += `${{{v}.checked}}${{ticks}}`;", f"{pad}}});"]


def statement(depth, indent):
    pad = "  " * indent
    if R.random() < 0.3:
        return page_statement(pad)
    pick = R.randrange(15 if depth > 0 else 12)
    if pick in (0, 1, 2):
        return [f"{pad}{element()}.textContent = {value()};"]
    if pick in (3, 4):
        return [f"{pad}{element()}.textContent += {value()};"]
    if pick == 5:
        return [f"{pad}log += `${{{element()}.textContent}}|`;"]
    if pick == 6:
        # An element cannot go inside itself, so only fresh ones are put anywhere.
        v = R.choice(VARS)
        parent = element()
        # Often there is a write waiting for the parent when the child arrives.
        waiting = [f"{pad}  {parent}.textContent = {value()};"] if R.random() < 0.5 else []
        return [f"{pad}{{", f'{pad}  const fresh: HTMLElement = document.createElement("{R.choice(["b", "i", "u"])}");',
                f"{pad}  fresh.textContent = {value()};"] + waiting + [f"{pad}  {parent}.appendChild(fresh);",
                f"{pad}  {v} = fresh;", f"{pad}}}"]
    if pick == 7:
        return [f"{pad}{R.choice(VARS)} = {element()};"]
    if pick == 8:
        return [f'{pad}log += `${{document.getElementById("{R.choice(HOSTS)}") === null}}|`;']
    if pick == 9:
        return [f"{pad}log += `${{{element()} === {element()}}}|`;"]
    if pick == 10:
        return [f"{pad}list[{R.randrange(2)}] = {element()};"]
    if pick == 11:
        return [f"{pad}box.item = {element()};"]
    if pick == 12:
        i = f"i{R.randrange(10 ** 6)}"
        body = []
        for _ in range(R.randint(1, 3)):
            body += statement(depth - 1, indent + 1)
        return [f"{pad}for (let {i}: i32 = 0; {i} < {R.randint(1, 4)}; {i}++) {{"] + body + [pad + "}"]
    if pick == 13:
        body = []
        for _ in range(R.randint(1, 3)):
            body += statement(depth - 1, indent + 1)
        return [f"{pad}if ({element()}.textContent.length > {R.randint(0, 4)}) {{"] + body + [pad + "}"]
    body = []
    for _ in range(R.randint(1, 3)):
        body += statement(0, indent + 1)
    return [f'{pad}listen({element()}, (): void => {{'] + body + [pad + "});"]


text = HEADER.split("\n") + """
function listen(element: HTMLElement, run: () => void): void {
  element.addEventListener("click", (): void => {
    run();
  });
}
""".split("\n") + ["interface Slot {", "  item: HTMLElement;", "}", ""]
names = []
for index in range(120):
    body = ['  let log: string = "";', f"  const n: i32 = {index};",
            '  let a: HTMLElement = find("h0");', '  let b: HTMLElement = find("h0");',
            '  let c: HTMLElement = find("h1");', '  let d: HTMLElement = document.createElement("p");',
            "  const list: HTMLElement[] = [find(\"h2\"), d];", "  const box: Slot = { item: c };",
            '  const x: HTMLInputElement = document.createElement("input");',
            '  const y: HTMLInputElement = document.createElement("input");',
            '  find("h2").appendChild(x);']
    for _ in range(R.randint(4, 14)):
        body += statement(2, 1)
    body.append("  return `${log}${a.textContent}/${b.textContent}/${c.textContent}/${d.textContent}`;")
    text += [f"export function g{index}(): string {{"] + body + ["}", ""]
    names.append(f"g{index}")

open(f"{out}/fuzz.ts", "w").write("\n".join(text))
json.dump(names, open(f"{out}/cases.json", "w"))
