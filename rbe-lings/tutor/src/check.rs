//! Checking a submission. An exercise: build, test, clippy, run (the same stages rustlings uses).
//! A capstone milestone: build the crate with its tests, run the milestone's test file, clippy.

use crate::course::{Check, Task};
use std::path::Path;
use std::process::Command;

pub struct CheckResult {
    pub ok: bool,
    pub output: String,
}

struct Out {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl Out {
    fn all(&self) -> String {
        format!("{}\n{}", self.stderr, self.stdout)
            .trim()
            .to_string()
    }
}

fn exec(cmd: &mut Command) -> Out {
    match cmd.output() {
        Ok(o) => Out {
            ok: o.status.success(),
            stdout: String::from_utf8_lossy(&o.stdout).trim_end().to_string(),
            stderr: String::from_utf8_lossy(&o.stderr).trim_end().to_string(),
        },
        Err(e) => Out {
            ok: false,
            stdout: String::new(),
            stderr: format!("couldn't run {cmd:?}: {e}"),
        },
    }
}

fn cargo(root: &Path, args: &[&str]) -> Out {
    exec(
        Command::new("cargo")
            .args(args)
            .args(["-q", "--color", "never"])
            .env("CARGO_TERM_PROGRESS_WHEN", "never")
            .current_dir(root),
    )
}

fn section(output: &mut String, title: &str, text: &str) {
    if !text.is_empty() {
        output.push_str(&format!("── {title} ──\n{text}\n\n"));
    }
}

pub fn check(root: &Path, task: &Task) -> CheckResult {
    match &task.check {
        Check::Exercise { test } => check_exercise(root, &task.name, *test),
        Check::Milestone { crate_name, test } => {
            check_milestone(&root.join("capstone"), crate_name, test)
        }
    }
}

fn check_milestone(workspace: &Path, crate_name: &str, test: &str) -> CheckResult {
    let mut output = String::new();
    let build = cargo(workspace, &["build", "-p", crate_name, "--tests"]);
    if !build.ok {
        section(&mut output, "compiler errors", &build.all());
        return CheckResult { ok: false, output };
    }
    let run = cargo(workspace, &["test", "-p", crate_name, "--test", test]);
    let text = if run.stdout.is_empty() {
        run.all()
    } else {
        run.stdout
    };
    section(&mut output, &format!("milestone tests ({test})"), &text);
    if !run.ok {
        return CheckResult { ok: false, output };
    }
    let clippy = cargo(workspace, &["clippy", "-p", crate_name]);
    if !clippy.stderr.contains("no such command") {
        section(&mut output, "clippy", &clippy.stderr);
        if !clippy.ok {
            return CheckResult { ok: false, output };
        }
    }
    CheckResult {
        ok: true,
        output: format!("✓ Milestone passed.\n\n{output}"),
    }
}

/// Build, test, clippy, run. Output shows what matters for the stage that failed (or, on
/// success, clippy's advice and the program's output) without repeating compiler warnings.
fn check_exercise(root: &Path, bin: &str, test: bool) -> CheckResult {
    let mut output = String::new();
    let fail = |output: String| CheckResult { ok: false, output };

    let build = cargo(root, &["build", "--bin", bin]);
    if !build.ok {
        section(&mut output, "compiler errors", &build.all());
        return fail(output);
    }

    if test {
        let test = cargo(root, &["test", "--bin", bin]);
        // The test harness reports on stdout; stderr only matters if the tests didn't build.
        let text = if test.stdout.is_empty() {
            test.all()
        } else {
            test.stdout
        };
        section(&mut output, "tests", &text);
        if !test.ok {
            return fail(output);
        }
    }

    let clippy = cargo(root, &["clippy", "--bin", bin, "--profile", "test"]);
    if !clippy.stderr.contains("no such command") {
        section(&mut output, "clippy", &clippy.stderr);
        if !clippy.ok {
            return fail(output);
        }
    }

    // Run the built binary directly, so cargo doesn't replay warnings into the program's output.
    let exe = root.join("target/debug").join(bin);
    let run = if exe.is_file() {
        exec(Command::new(&exe).current_dir(root))
    } else {
        cargo(root, &["run", "--bin", bin])
    };
    section(&mut output, "program output", &run.all());
    if !run.ok {
        return fail(output);
    }

    CheckResult {
        ok: true,
        output: format!("✓ All checks passed.\n\n{output}"),
    }
}
