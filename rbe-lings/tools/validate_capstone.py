#!/usr/bin/env python3
"""Validate capstone milestones.

usage: python3 tools/validate_capstone.py capstone/milestones/<part>.toml [...]

Checks, in a private copy of capstone/ (so several runs can go at once):
  1. metadata: every file, solution, lesson and test file named exists; lessons start with `# `
  2. the starting point: the milestone's crate builds with all its tests (`cargo build --tests`),
     and every milestone test FAILS
  3. with capstone/solutions/ copied over: every milestone test PASSES, the crates pass
     `cargo clippy --all-targets -- -D warnings`, and solution files are rustfmt-clean
Extra environment for the tests (e.g. LD_LIBRARY_PATH for CUDA) is taken from the caller.
"""
import os, shutil, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CAP = ROOT / "capstone"


def run(cmd, cwd, env):
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    return p.returncode == 0, p.stderr + p.stdout


def main():
    problems, milestones = [], []
    for f in sys.argv[1:]:
        part = tomllib.loads(Path(f).read_text())
        if not part.get("title"):
            problems.append(f"{f}: needs a top-level `title`")
        milestones += part.get("milestone", [])
    tag = "-".join(Path(f).stem for f in sys.argv[1:]) or "all"
    work = ROOT / "target" / "validate-capstone" / tag
    env = dict(os.environ, CARGO_TERM_COLOR="never", CARGO_TARGET_DIR=str(work / "target"))

    for m in milestones:
        name = m.get("name", "?")
        for key in ("name", "title", "crate", "dir", "test", "files", "lessons", "hint"):
            if key not in m:
                problems.append(f"{name}: missing `{key}`")
        if not (CAP / m["dir"] / "tests" / f'{m["test"]}.rs').is_file():
            problems.append(f"{name}: no test file {m['dir']}/tests/{m['test']}.rs")
        for rel in m.get("files", []):
            if not (CAP / rel).is_file():
                problems.append(f"{name}: missing {rel}")
            if not (CAP / "solutions" / rel).is_file():
                problems.append(f"{name}: missing solution solutions/{rel}")
        for lesson in m.get("lessons", []):
            p = ROOT / lesson
            if not p.is_file() or not p.read_text().startswith("# "):
                problems.append(f"{name}: lesson {lesson} missing or not starting with `# Title`")
    if problems:
        return report(problems)

    crates = sorted({m["crate"] for m in milestones})
    pkgs = [a for c in crates for a in ("-p", c)]

    def fresh_copy(with_solutions):
        ws = work / "ws"
        if ws.exists():
            shutil.rmtree(ws)
        # copy, not copy2, here and below: fresh mtimes, so cargo never reuses a build of the
        # other variant from the shared target dir.
        shutil.copytree(
            CAP, ws, ignore=shutil.ignore_patterns("target", "solutions", ".cuda*"), copy_function=shutil.copy
        )
        if with_solutions:
            shutil.copytree(CAP / "solutions", ws, dirs_exist_ok=True, copy_function=shutil.copy)
        return ws

    ws = fresh_copy(False)
    ok, out = run(["cargo", "build", "-q", "--tests", *pkgs], ws, env)
    if not ok:
        problems.append(f"the starting point doesn't build:\n{out[-4000:]}")
    else:
        for m in milestones:
            ok, _ = run(["cargo", "test", "-q", "-p", m["crate"], "--test", m["test"]], ws, env)
            if ok:
                problems.append(f'{m["name"]}: its test already passes before any work')
            print(f'checked start of {m["name"]}', flush=True)

    ws = fresh_copy(True)
    for m in milestones:
        ok, out = run(["cargo", "test", "-q", "-p", m["crate"], "--test", m["test"]], ws, env)
        if not ok:
            problems.append(f'{m["name"]}: fails with the solutions:\n{out[-4000:]}')
        print(f'checked solution of {m["name"]}', flush=True)
    ok, out = run(["cargo", "clippy", "-q", "--all-targets", *pkgs, "--", "-D", "warnings"], ws, env)
    if not ok:
        problems.append(f"solutions aren't clippy-clean:\n{out[-4000:]}")
    sol_files = sorted({str(CAP / "solutions" / f) for m in milestones for f in m["files"] if f.endswith(".rs")})
    if sol_files:
        ok, out = run(["rustfmt", "--check", "--edition", "2024", *sol_files], ROOT, env)
        if not ok:
            problems.append(f"solutions aren't rustfmt-formatted:\n{out[-2000:]}")
    report(problems)


def report(problems):
    for p in problems:
        print("✗", p)
    print("OK" if not problems else f"{len(problems)} problem(s)")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
