#!/usr/bin/env python3
"""Fold fragments/*.toml into info.toml and course.toml.

usage: python3 tools/merge_fragments.py fragments/04_types.toml [...]

Each fragment entry has the info.toml keys plus `after = "<page>.md"`. The entry is appended to
info.toml in course order, and an `{ exercise = "<name>" }` step is inserted into course.toml
after the step that reads that page (after any exercises already placed there). Entries already
present in info.toml are skipped, so running it twice is harmless.
"""
import re, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
info_path, course_path = ROOT / "info.toml", ROOT / "course.toml"
existing = {e["name"] for e in tomllib.loads(info_path.read_text())["exercises"]}
course = course_path.read_text().splitlines()

def toml_str(s):
    return '"""\n' + s.strip().replace("\\", "\\\\").replace('"""', '\\"\\"\\"') + '"""'

info_add = []
for frag in sys.argv[1:]:
    entries = tomllib.loads(Path(frag).read_text())["exercises"]
    for e in entries:
        if e["name"] in existing:
            continue
        existing.add(e["name"])
        block = ["", "[[exercises]]", f'name = "{e["name"]}"', f'dir = "{e["dir"]}"']
        if e.get("test", True) is False:
            block.append("test = false")
        block.append("hint = " + toml_str(e["hint"]))
        info_add.extend(block)
        # course.toml: insert after the read step for `after` and any exercises following it.
        read = next(i for i, l in enumerate(course) if f'{{ read = "{e["after"]}" }}' in l)
        j = read + 1
        while j < len(course) and "{ exercise = " in course[j]:
            j += 1
        course.insert(j, f'  {{ exercise = "{e["name"]}" }},')

info_path.write_text(info_path.read_text().rstrip("\n") + "\n" + "\n".join(info_add) + "\n")
course_path.write_text("\n".join(course) + "\n")
print(f"added {sum(1 for l in info_add if l == '[[exercises]]')} exercises")
