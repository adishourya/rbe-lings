#!/usr/bin/env python3
"""Validate exercise chapters without touching the shared Cargo.toml.

usage: python3 tools/validate.py <fragment.toml> [<fragment.toml> ...]

A fragment is an info.toml-style file with [[exercises]] entries (name, dir, test, hint) plus an
`after` key saying which page the exercise follows: a book page (`hello/print.md`, relative to
src/) or a lesson (`lessons/21_smart_pointers/01_deref.md`). A top-level `dependencies` string
(Cargo.toml syntax) adds crates the exercises need. For every exercise it checks
what `rustlings dev check` would: the exercise has a `// TODO`, it does NOT pass (build, test, run),
and its solution passes `cargo clippy --profile test -- -D warnings`, its tests, a run, and
`rustfmt --check`. It builds in a private cargo project under target/validate/<fragment name>, so
several validations can run at once.
"""
import os, subprocess, sys, tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BOOK = ROOT.parent / "src"


def run(cmd, cwd, env=None):
    p = subprocess.run(cmd, cwd=cwd, env=env, capture_output=True, text=True)
    return p.returncode == 0, (p.stderr + p.stdout)


def main():
    problems = []
    for frag_path in sys.argv[1:]:
        frag = tomllib.loads(Path(frag_path).read_text())
        exercises = frag.get("exercises", [])
        proj = ROOT / "target" / "validate" / Path(frag_path).stem
        proj.mkdir(parents=True, exist_ok=True)
        bins = []
        for ex in exercises:
            for kind, suffix in (("exercises", ""), ("solutions", "_sol")):
                path = ROOT / kind / ex["dir"] / f'{ex["name"]}.rs'
                bins.append(f'  {{ name = "{ex["name"]}{suffix}", path = "{path}" }},')
        (proj / "Cargo.toml").write_text(
            "bin = [\n" + "\n".join(bins) + "\n]\n\n[package]\nname = \"validate\"\n"
            "edition = \"2024\"\npublish = false\n\n[dependencies]\n"
            + frag.get("dependencies", "")
        )
        env = dict(os.environ, CARGO_TERM_COLOR="never")
        for ex in exercises:
            name, test = ex["name"], ex.get("test", True)
            ex_file = ROOT / "exercises" / ex["dir"] / f"{name}.rs"
            sol_file = ROOT / "solutions" / ex["dir"] / f"{name}.rs"
            tag = f'{ex["dir"]}/{name}'
            for f in (ex_file, sol_file):
                if not f.is_file():
                    problems.append(f"{tag}: missing {f}")
            if not (ex_file.is_file() and sol_file.is_file()):
                continue
            if not ex.get("hint", "").strip():
                problems.append(f"{tag}: empty hint")
            after = ex.get("after")
            is_page = bool(after) and (BOOK / after).is_file()
            is_lesson = bool(after) and after.startswith("lessons/") and (ROOT / after).is_file()
            if not (is_page or is_lesson):
                problems.append(
                    f"{tag}: `after` must name a book page (src/...) or a lesson (lessons/...), got {after!r}"
                )
            elif is_lesson and not (ROOT / after).read_text().startswith("# "):
                problems.append(f"{tag}: lesson {after} must start with a `# Title` line")
            if "// TODO" not in ex_file.read_text():
                problems.append(f"{tag}: exercise has no `// TODO` comment")

            # The exercise must not already pass.
            ok, _ = run(["cargo", "build", "-q", "--bin", name], proj, env)
            if ok and test:
                ok, _ = run(["cargo", "test", "-q", "--bin", name], proj, env)
            if ok:
                ok, _ = run(["cargo", "run", "-q", "--bin", name], proj, env)
            if ok:
                problems.append(f"{tag}: the unsolved exercise already passes")

            # The solution must pass everything, warning-free.
            sol = f"{name}_sol"
            steps = [["cargo", "clippy", "-q", "--bin", sol, "--profile", "test", "--", "-D", "warnings"]]
            if test:
                steps.append(["cargo", "test", "-q", "--bin", sol])
            steps.append(["cargo", "run", "-q", "--bin", sol])
            for cmd in steps:
                ok, out = run(cmd, proj, env)
                if not ok:
                    problems.append(f"{tag}: solution fails `{' '.join(cmd[:2])}`:\n{out[-3000:]}")
                    break
            ok, out = run(["rustfmt", "--check", "--edition", "2024", str(sol_file)], proj, env)
            if not ok:
                problems.append(f"{tag}: solution isn't rustfmt-formatted (run rustfmt --edition 2024 on it)")
            print(f"checked {tag}", flush=True)
    for p in problems:
        print("✗", p)
    print("OK" if not problems else f"{len(problems)} problem(s)")
    sys.exit(1 if problems else 0)


if __name__ == "__main__":
    main()
