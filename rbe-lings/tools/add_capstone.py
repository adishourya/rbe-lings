#!/usr/bin/env python3
"""Add (or replace) capstone chapters in course.toml from capstone/milestones/<part>.toml.

usage: python3 tools/add_capstone.py capstone/milestones/alloc.toml [...]   (in course order)

Each file becomes a [[chapter]] titled by its `title`: for every milestone, its lessons (each only
the first time it's listed), then the milestone itself. With `optional = true` in the file, the
chapter's milestones don't lock anything after them.
"""
import sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "tools"))
course_path = ROOT / "course.toml"
course = course_path.read_text().splitlines()


def replace_chapter(lines, title, steps, optional=False):
    parts = "\n".join(lines).split("\n[[chapter]]\n")
    parts = [p for p in parts if not p.startswith(f'title = "{title}"')]
    head = f'title = "{title}"\n' + ("optional = true\n" if optional else "")
    parts.append(head + "steps = [\n" + "\n".join(steps) + "\n]\n")
    return "\n[[chapter]]\n".join(p.rstrip("\n") + "\n" for p in parts).splitlines()


for f in sys.argv[1:]:
    part = tomllib.loads(Path(f).read_text())
    steps, seen = [], set()
    for m in part["milestone"]:
        for lesson in m["lessons"]:
            rel = str(Path(lesson).relative_to("lessons"))
            if rel not in seen:
                seen.add(rel)
                steps.append(f'  {{ lesson = "{rel}" }},')
        steps.append(f'  {{ milestone = "{m["name"]}" }},')
    course = replace_chapter(course, part["title"], steps, part.get("optional", False))
    print(f'{part["title"]}: {len(part["milestone"])} milestones')
course_path.write_text("\n".join(course) + "\n")
