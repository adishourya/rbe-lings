#!/usr/bin/env python3
"""Checks that the exercises of the course say clearly what they want.

The file with the task (the exercise itself, or its main.rs) begins with a comment in four parts:

    GOAL     what the exercise is about, in one or two sentences
    DO       numbered steps: which function or line, and what it should do afterwards
    RULES    what has to stay as it is, and everything that `forbid` and `require` in info.toml check
    PRINTS   what the finished program prints: "PRINTS, when it's right" if that's the exact text, and only
             "PRINTS" if it's described, because it's the answer to a question or changes with every run

`expect` in info.toml must be in PRINTS, word for word, and must not be in a quiz. With --run, PRINTS
is also compared with what each solution really prints (needs a minute or so the first time).

usage: python3 tools/check_headers.py [--run]
"""
import os, re, shutil, subprocess, sys, tempfile, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WIDTH = 100


def exercises():
    course = tomllib.loads((ROOT / "course.toml").read_text())
    info = {e["name"]: e for e in tomllib.loads((ROOT / "info.toml").read_text())["exercises"]}
    for chapter in course["chapter"]:
        for step in chapter["steps"]:
            entry = info.get(step.get("exercise"))
            if entry:
                yield entry


def task_file(entry):
    base = ROOT / "exercises" / entry["dir"]
    if "files" not in entry:
        return base / f"{entry['name']}.rs"
    return base / entry["name"] / next(f for f in entry["files"] if f.endswith("main.rs"))


def lines(text):
    return [line.rstrip() for line in text.strip("\n").split("\n")]


def parts(path):
    """The parts of the header, whether PRINTS is the exact output, and what it shows."""
    header = []
    for line in path.read_text().split("\n"):
        if not line.startswith("//"):
            break
        header.append(line[2:])
    names = [w[0] for line in header if (w := re.findall(r"^ (GOAL|DO|RULES|PRINTS)\b", line))]
    start = next((i for i, line in enumerate(header) if line.startswith(" PRINTS")), len(header))
    exact = "when it's right" in "".join(header[start : start + 1])
    shown = []
    for line in header[start + 1 :]:
        if line and not line.startswith("   "):
            break
        shown.append(line[3:])
    return names, exact, lines("\n".join(shown))


def outputs(entries):
    """What the solutions print, built in a copy of the course."""
    with tempfile.TemporaryDirectory() as folder:
        copy = Path(folder) / "course"
        skip = shutil.ignore_patterns("target", ".rbe-*", "capstone", "tutor", "appendix")
        shutil.copytree(ROOT, copy, ignore=skip)
        shutil.copytree(copy / "solutions", copy / "exercises", dirs_exist_ok=True)
        bins = [part for e in entries for part in ("--bin", e["name"])]
        subprocess.run(["cargo", "build", "--quiet", *bins], cwd=copy, check=True, env={**os.environ, "RUSTFLAGS": "-Awarnings"})
        for e in entries:
            program = copy / "target" / "debug" / e["name"]
            yield e, subprocess.run([program], capture_output=True, text=True).stdout


def main():
    problems = []
    entries = list(exercises())
    for e in entries:
        path = task_file(e)
        say = lambda what: problems.append(f"{path.relative_to(ROOT)}: {what}")
        names, exact, shown = parts(path)
        if names != ["GOAL", "DO", "RULES", "PRINTS"]:
            say(f"the header has {names}, instead of GOAL, DO, RULES and PRINTS")
        if "expect" in e:
            there = "\n".join(lines(e["expect"])) in "\n".join(shown)
            if e.get("quiz") and there:
                say("the header gives the answer of the quiz away")
            if not e.get("quiz") and not there:
                say("PRINTS isn't what `expect` in info.toml says")
        long = [n for n, line in enumerate(path.read_text().split("\n"), 1) if len(line) > WIDTH]
        if e.get("quiz") and exact:
            say("the header of a quiz shows the output")
        if long:
            say(f"longer than {WIDTH} characters: line {long[0]}")
    if "--run" in sys.argv:
        ours = [e for e in entries if "package" not in e and parts(task_file(e))[1]]
        for e, printed in outputs(ours):
            if lines(printed) != parts(task_file(e))[2]:
                problems.append(f"{e['name']}: the solution prints something else than PRINTS says")
    print("\n".join(problems) or f"✓ {len(entries)} headers say what's wanted")
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
