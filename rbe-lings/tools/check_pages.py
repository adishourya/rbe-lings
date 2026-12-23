#!/usr/bin/env python3
"""Compiles and runs every example on the pages of chapters 1 to 16.

Rust: `compile_fail` examples must fail, `ignore` ones (parts of several files) are skipped, and all
others must compile and run. C (`c,wrong`): must compile, and then really go wrong. The compiler's
sanitizers have to catch it. With `quiet` they can't see it: it runs to the end with a wrong result,
which -v shows, to compare with what the page says.

usage: python3 tools/check_pages.py [-v] [part of a page's name]    (-v also shows what each prints)
"""
import re, subprocess, sys, tempfile, tomllib
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LAST = 16


def pages():
    for chapter in tomllib.loads((ROOT / "course.toml").read_text())["chapter"]:
        number = chapter["title"].split(" ")[0]
        if number.isdigit() and int(number) <= LAST:
            yield from (ROOT / "lessons" / s["lesson"] for s in chapter["steps"] if "lesson" in s)


def output(command, **more):
    r = subprocess.run(command, capture_output=True, timeout=20, **more)
    return r.returncode, r.stdout.decode(errors="replace"), r.stderr.decode(errors="replace")


def check_rust(src, where, flags, code):
    src.write_text(re.sub(r"(?m)^# ", "", code))  # lines that the page hides
    exe = src.with_suffix("")
    failed, _, errors = output(["rustc", "--edition=2024", "-Awarnings", "-o", exe, src], cwd=ROOT)
    if "compile_fail" in flags:
        first = next((l for l in errors.splitlines() if l.startswith("error")), "")
        return not failed, f"{where} → {first or 'should not compile'}"
    if failed:
        return True, f"{where}\n{errors}"
    failed, out, errors = output([exe])
    return bool(failed), f"{where}\n{out}{errors}"


def check_c(src, where, flags, code):
    src = src.with_suffix(".c")
    hidden = re.findall(r"(?m)^# (.*)$", code)  # the #include lines, which belong at the top
    src.write_text("\n".join(hidden) + "\n" + re.sub(r"(?m)^# .*\n?", "", code))
    exe = src.with_suffix("")
    base = ["gcc", "-w", "-g", "-pthread", "-o", exe, src]
    failed, _, errors = output(base)
    if failed:
        return True, f"{where} (C)\n{errors}"
    if "quiet" in flags:
        failed, out, errors = output([exe])
        return bool(failed), f"{where} (C, quiet)\n{out}{errors}"
    output([*base, "-fsanitize=address,undefined", "-fno-omit-frame-pointer"])
    failed, out, errors = output([exe])
    found = re.search(r"ERROR: (.*?)(?: on | \(pc|$)|runtime error: (.*)", errors, re.M)
    return not found, f"{where} (C) → {found.group(0) if found else 'nothing goes wrong'}\n{out}"


def check(job):
    page, line, language, flags, code, tmp = job
    src = Path(tmp) / f"{page.parent.name}_{page.stem}_{line}.rs"
    where = f"{page.relative_to(ROOT)}:{line}"
    return (check_rust if language == "rust" else check_c)(src, where, flags, code)


def main():
    only = next((a for a in sys.argv[1:] if a != "-v"), "")
    jobs = []
    with tempfile.TemporaryDirectory() as tmp:
        for page in pages():
            text = page.read_text()
            for m in re.finditer(r"^```(rust|c)\b([^\n]*)\n(.*?)^```$", text, re.S | re.M):
                if "ignore" not in m.group(2) and only in str(page):
                    line = text[: m.start()].count("\n") + 1
                    jobs.append((page, line, *m.groups(), tmp))
        with ThreadPoolExecutor(8) as pool:
            results = list(pool.map(check, jobs))
    bad = [text for failed, text in results if failed]
    print("\n".join(text for _, text in results) if "-v" in sys.argv else "\n".join(bad))
    print(f"{len(jobs)} examples ({sum(j[2] == 'c' for j in jobs)} in C), {len(bad)} problems")
    return bool(bad)


sys.exit(main())
