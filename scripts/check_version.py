#!/usr/bin/env python3
import json
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def versions():
    rust = tomllib.loads((ROOT / "crates/espn_sdk/Cargo.toml").read_text())["package"]["version"]
    python = tomllib.loads((ROOT / "crates/espn_sdk_py/pyproject.toml").read_text())["project"]["version"]
    node = json.loads((ROOT / "crates/espn_sdk_node/package.json").read_text())["version"]
    return {"rust": rust, "python": python, "node": node}


def main():
    if len(sys.argv) != 3:
        print("usage: check_version.py <tag> <rust|python|node|all>", file=sys.stderr)
        return 2
    tag, which = sys.argv[1], sys.argv[2]
    plain = tag.removeprefix("refs/tags/")
    if not re.fullmatch(r"v\d+\.\d+\.\d+", plain):
        print(
            f"tag {tag} is not a plain vX.Y.Z tag; pre-release and other tags are not supported",
            file=sys.stderr,
        )
        return 1
    want = plain.removeprefix("v")
    found = versions()
    names = list(found) if which == "all" else [which]
    bad = [f"{n} is {found[n]}" for n in names if found.get(n) != want]
    if bad:
        print(f"tag {tag} does not match: " + ", ".join(bad), file=sys.stderr)
        return 1
    print(f"tag {tag} matches {', '.join(names)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
