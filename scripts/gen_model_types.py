"""Write the Python and TypeScript types for the mapped models.

usage: gen_model_types.py [--check]

Reads the Rust structs in crates/espn_sdk/src/models and rewrites the block
after the "models: begin" line of each type file, up to its last line. With
--check it writes nothing and fails when a file is out of date.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).parent.parent
MODELS = ROOT / "crates/espn_sdk/src/models"
PYTHON = ROOT / "crates/espn_sdk_py/python/espn_sdk/types.py"
NODE = ROOT / "crates/espn_sdk_node/types.d.ts"
RENAMED = {"Record": "TeamRecord"}
INTEGERS = {"u16", "u32", "i32", "i64"}
STRINGS = {"SmolStr", "OffsetDateTime"}


def structs():
    found = {}
    for path in sorted(MODELS.glob("*.rs")):
        if path.name in ("mod.rs", "params.rs", "player_filter.rs"):
            continue
        text = path.read_text()
        for name, body in re.findall(r"^pub struct (\w+) \{\n(.*?)^\}", text, re.S | re.M):
            found[name] = fields(body, r"    pub (\w+): (.+),")
        for name, body in re.findall(r"^pub enum (\w+) \{\n.*?^    Market \{\n(.*?)^    \}", text, re.S | re.M):
            found[name] = fields(body, r"        (\w+): (.+),")
    params = (MODELS / "params.rs").read_text()
    body = re.search(r"^pub struct SeasonWeek \{\n(.*?)^\}", params, re.S | re.M)[1]
    found["SeasonWeek"] = fields(body, r"    pub (\w+): (.+),")
    return found


def fields(body, pattern):
    out = []
    skip = shown = False
    for line in body.splitlines():
        if "#[serde(skip)]" in line:
            skip = True
        elif "ser::shown" in line:
            shown = True
        elif match := re.fullmatch(pattern, line):
            if not skip:
                out.append((match[1], match[2], shown))
            skip = shown = False
    return out


def convert(rust, shown, names, target):
    def inner(t, shown=shown):
        return convert(t, shown, names, target)

    python = target == "python"
    rust = re.sub(r"^crate::[\w:]+::(\w+)$", r"\1", rust)
    if match := re.fullmatch(r"Option<(.+)>", rust):
        return f"Optional[{inner(match[1])}]" if python else f"{inner(match[1])} | null"
    if match := re.fullmatch(r"Vec<(.+)>|SmallVec<\[(.+); \d+\]>", rust):
        item = inner(match[1] or match[2])
        return f"List[{item}]" if python else f"{item}[]"
    if match := re.fullmatch(r"BTreeMap<i64, (.+)>", rust):
        item = inner(match[1])
        return f"Dict[str, {item}]" if python else f"{{ [id: string]: {item} }}"
    if shown or rust in STRINGS:
        return "str" if python else "string"
    if rust == "bool":
        return "bool" if python else "boolean"
    if rust in INTEGERS:
        return "int" if python else "number"
    if rust == "f64":
        return "float" if python else "number"
    if rust == "NflOdds":
        return "Optional[NflOdds]" if python else "NflOdds | null"
    if rust in names:
        return RENAMED.get(rust, rust)
    sys.exit(f"no type for {rust}")


def camel(name):
    head, *rest = name.split("_")
    return head + "".join(word.capitalize() for word in rest)


def python_block(models):
    lines = []
    for name, members in models.items():
        lines.append(f"class {RENAMED.get(name, name)}(TypedDict):")
        lines += [f"    {field}: {convert(rust, shown, models, 'python')}" for field, rust, shown in members]
        lines.append("")
    names = sorted(["PlayerSort", *(RENAMED.get(name, name) for name in models)])
    lines += ["__all__ = [", *(f'    "{name}",' for name in names), "]", ""]
    return lines


def node_block(models):
    lines = []
    for name, members in models.items():
        lines.append(f"export interface {RENAMED.get(name, name)} {{")
        lines += [f"  {camel(field)}: {convert(rust, shown, models, 'node')}" for field, rust, shown in members]
        lines += ["}", ""]
    return lines


def main():
    check = sys.argv[1:] == ["--check"]
    if sys.argv[1:] and not check:
        sys.exit(__doc__)
    models = structs()
    stale = []
    for path, block in ((PYTHON, python_block(models)), (NODE, node_block(models))):
        text = path.read_text()
        head, rest = text.split("models: begin\n")
        tail = rest.splitlines(keepends=True)[-1]
        new = head + "models: begin\n" + "\n".join([*block, tail])
        if new != text:
            stale.append(str(path.relative_to(ROOT)))
            if not check:
                path.write_text(new)
    if check and stale:
        sys.exit(f"out of date: {', '.join(stale)}; run just types")


if __name__ == "__main__":
    main()
