#!/usr/bin/env python3
"""Fold fragments/*.toml into info.toml and course.toml.

A fragment with a top-level `title` is a whole new chapter built on our own lessons
(`after = "lessons/<dir>/NN_x.md"`): it becomes a [[chapter]] in course.toml with every lesson of
lessons/<dir>/ in filename order, each followed by its exercises (replacing a chapter of the same
title if there is one). Otherwise the exercises are slotted into the book chapters:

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

def replace_chapter(lines, title, steps, before=None, optional=False):
    """Drop any chapter with this title, then add it with `steps`: at the end, or just before the
    chapter titled `before`. An optional chapter's exercises don't lock the ones after it."""
    text = "\n".join(lines)
    parts = text.split("\n[[chapter]]\n")
    parts = [p for p in parts if not p.startswith(f'title = "{title}"')]
    chapter = f'title = "{title}"\n'
    if optional:
        chapter += "optional = true\n"
    chapter += "steps = [\n" + "\n".join(steps) + "\n]\n"
    if before is None:
        parts.append(chapter)
    else:
        at = next(i for i, p in enumerate(parts) if p.startswith(f'title = "{before}"'))
        parts.insert(at, chapter)
    return "\n[[chapter]]\n".join(p.rstrip("\n") + "\n" for p in parts).splitlines()

info_add = []
for frag in sys.argv[1:]:
    data = tomllib.loads(Path(frag).read_text())
    entries = data["exercises"]
    if "title" in data:
        lesson_dir = Path(entries[0]["after"]).parent
        steps = []
        for lesson in sorted((ROOT / lesson_dir).glob("*.md")):
            rel = lesson.relative_to(ROOT)
            steps.append(f'  {{ lesson = "{rel.relative_to("lessons")}" }},')
            steps += [f'  {{ exercise = "{e["name"]}" }},' for e in entries if e["after"] == str(rel)]
        course = replace_chapter(
            course, data["title"], steps, data.get("before"), data.get("optional", False)
        )
    for e in entries:
        if e["name"] in existing:
            continue
        existing.add(e["name"])
        block = ["", "[[exercises]]", f'name = "{e["name"]}"', f'dir = "{e["dir"]}"']
        if e.get("test", True) is False:
            block.append("test = false")
        block.append("hint = " + toml_str(e["hint"]))
        info_add.extend(block)
        if "title" in data:
            continue
        # course.toml: insert after the read step for `after` and any exercises following it.
        read = next(i for i, l in enumerate(course) if f'{{ read = "{e["after"]}" }}' in l)
        j = read + 1
        while j < len(course) and "{ exercise = " in course[j]:
            j += 1
        course.insert(j, f'  {{ exercise = "{e["name"]}" }},')

info_path.write_text(info_path.read_text().rstrip("\n") + "\n" + "\n".join(info_add) + "\n")
deps = [tomllib.loads(Path(f).read_text()).get("dependencies", "") for f in sys.argv[1:]]
deps = [d.strip() for d in deps if d.strip()]
if deps:
    print("NOTE: add these to [dependencies] in Cargo.toml:\n" + "\n".join(deps))
course_path.write_text("\n".join(course) + "\n")
print(f"added {sum(1 for l in info_add if l == '[[exercises]]')} exercises")
