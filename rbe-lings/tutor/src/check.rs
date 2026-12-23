//! Checking a submission. An exercise: build, test, clippy, run (the same stages rustlings uses).
//! A capstone milestone: build the crate with its tests, run the milestone's test file, clippy.

use crate::course::{Check, Rules, Task};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long a program may run. The exercises finish at once, unless a loop never ends.
const RUN_LIMIT: Duration = Duration::from_secs(10);
/// How much output is kept. An endless loop that prints makes gigabytes.
const OUTPUT_LIMIT: u64 = 64 * 1024;

pub struct CheckResult {
    pub ok: bool,
    pub output: String,
    /// Clippy had nothing at all to say.
    pub clippy_clean: bool,
}

impl CheckResult {
    fn failed(output: String) -> CheckResult {
        CheckResult {
            ok: false,
            output,
            clippy_clean: false,
        }
    }

    /// Failed for a reason of our own. Starts like a compiler error, so it's shown as one.
    fn because(mut output: String, reason: &str) -> CheckResult {
        output.insert_str(0, &format!("── not yet ──\nerror: {reason}\n\n"));
        CheckResult::failed(output)
    }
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

/// Runs a program that may never end. Returns its output, and whether it had to be stopped.
fn run_limited(cmd: &mut Command, limit: Duration) -> (Out, bool) {
    fn keep(mut from: impl Read + Send + 'static) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut kept = Vec::new();
            let _ = from.by_ref().take(OUTPUT_LIMIT).read_to_end(&mut kept);
            // Go on reading, so the program isn't stuck on a full pipe.
            let _ = std::io::copy(&mut from, &mut std::io::sink());
            String::from_utf8_lossy(&kept).trim_end().to_string()
        })
    }
    let spawned = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => {
            let out = Out {
                ok: false,
                stdout: String::new(),
                stderr: format!("couldn't run {cmd:?}: {e}"),
            };
            return (out, false);
        }
    };
    let stdout = child.stdout.take().map(keep);
    let stderr = child.stderr.take().map(keep);
    let start = Instant::now();
    let (ok, stopped) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.success(), false),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(5)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break (false, true);
            }
        }
    };
    let text = |t: Option<std::thread::JoinHandle<String>>| {
        t.and_then(|t| t.join().ok()).unwrap_or_default()
    };
    let out = Out {
        ok,
        stdout: text(stdout),
        stderr: text(stderr),
    };
    (out, stopped)
}

fn cargo_command(root: &Path, args: &[&str]) -> Command {
    let mut cargo = Command::new("cargo");
    cargo
        .args(args)
        .args(["-q", "--color", "never"])
        .env("CARGO_TERM_PROGRESS_WHEN", "never")
        .current_dir(root);
    cargo
}

fn cargo(root: &Path, args: &[&str]) -> Out {
    exec(&mut cargo_command(root, args))
}

fn section(output: &mut String, title: &str, text: &str) {
    if !text.is_empty() {
        output.push_str(&format!("── {title} ──\n{text}\n\n"));
    }
}

/// The code without its comments; strings stay. Lines keep their numbers.
fn without_comments(code: &str) -> String {
    let c: Vec<char> = code.chars().collect();
    let at = |i: usize| c.get(i).copied().unwrap_or('\0');
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        if at(i) == '/' && at(i + 1) == '/' {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if at(i) == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            while i < c.len() {
                match (at(i), at(i + 1)) {
                    ('/', '*') => (depth, i) = (depth + 1, i + 2),
                    ('*', '/') => (depth, i) = (depth - 1, i + 2),
                    ('\n', _) => {
                        out.push('\n');
                        i += 1;
                    }
                    _ => i += 1,
                }
                if depth == 0 {
                    break;
                }
            }
        } else if at(i) == 'r' && (at(i + 1) == '"' || at(i + 1) == '#') && !joined(&out) {
            // A raw string, r#"..."#: it ends at a quote with as many #s.
            let hashes = c[i + 1..].iter().take_while(|&&x| x == '#').count();
            if at(i + 1 + hashes) != '"' {
                out.push('r');
                i += 1;
                continue;
            }
            let end: String = std::iter::once('"')
                .chain("#".repeat(hashes).chars())
                .collect();
            let start = i + 2 + hashes;
            let rest: String = c[start..].iter().collect();
            let len = rest
                .find(&end)
                .map_or(rest.chars().count(), |b| rest[..b].chars().count());
            let stop = (start + len + end.len()).min(c.len());
            out.extend(&c[i..stop]);
            i = stop;
        } else if at(i) == '"' {
            out.push('"');
            i += 1;
            while i < c.len() {
                out.push(c[i]);
                i += 1;
                match c[i - 1] {
                    '\\' if i < c.len() => {
                        out.push(c[i]);
                        i += 1;
                    }
                    '"' => break,
                    _ => {}
                }
            }
        } else if at(i) == '\'' && at(i + 1) == '"' && at(i + 2) == '\'' {
            out.push_str("'\"'");
            i += 3;
        } else {
            out.push(c[i]);
            i += 1;
        }
    }
    out
}

/// Whether the text ends in the middle of a word.
fn joined(text: &str) -> bool {
    text.chars()
        .next_back()
        .is_some_and(|p| p.is_alphanumeric() || p == '_')
}

/// The first line that still has a `__` to fill in.
fn blank(code: &str) -> Option<(usize, &str)> {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    code.lines().enumerate().find_map(|(n, line)| {
        line.match_indices("__")
            .any(|(i, _)| {
                let before = line[..i].chars().next_back();
                // "Ru\x73__!": an escape before the blank isn't a word.
                let escape =
                    i >= 4 && line.is_char_boundary(i - 4) && line[i - 4..].starts_with("\\x");
                (!word(before) || escape) && !word(line[i + 2..].chars().next())
            })
            .then(|| (n + 1, line.trim()))
    })
}

fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// What the rules say about the source itself.
fn source_problem(rules: &Rules, source: &str) -> Option<String> {
    let code = without_comments(source);
    if let Some((line, text)) = blank(&code) {
        return Some(format!("line {line} still has a blank to fill: {text}"));
    }
    let code = squeeze(&code);
    let with_comments = squeeze(source);
    let missing = rules.require.iter().any(|r| {
        let times = rules.require.iter().filter(|x| *x == r).count();
        // Only a comment can meet a rule that asks for one.
        let place = if r.starts_with("//") {
            &with_comments
        } else {
            &code
        };
        place.matches(&squeeze(r)).count() < times
    });
    let present = rules.forbid.iter().any(|f| code.contains(&squeeze(f)));
    (missing || present).then(|| match &rules.rule {
        Some(rule) => rule.clone(),
        None => format!(
            "this exercise wants {} in the code",
            rules
                .require
                .iter()
                .map(|r| format!("`{r}`"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    })
}

/// What the rules say about the program's output.
fn output_problem(rules: &Rules, stdout: &str) -> Option<String> {
    let trim = |t: &str| {
        let lines = t.lines().map(str::trim_end);
        lines.collect::<Vec<_>>().join("\n")
    };
    if let Some(avoid) = &rules.avoid
        && stdout.contains(avoid.as_str())
    {
        return Some(rules.rule.clone().unwrap_or_else(|| {
            format!("the program must not get to the line that prints \"{avoid}\"")
        }));
    }
    let expect = rules.expect.as_ref()?;
    if trim(stdout).contains(&trim(expect)) {
        return None;
    }
    Some(match (&rules.rule, rules.quiz) {
        (Some(rule), true) => rule.clone(),
        (None, true) => "that's not the answer yet".into(),
        _ => format!("the program should print this:\n{expect}\n"),
    })
}

/// The failures of hidden tests in plain words: "left" and "right" mean nothing to somebody who
/// hasn't seen a test yet.
fn plain_failures(output: &str) -> Option<String> {
    let mut found = String::new();
    let mut lines = output.lines().peekable();
    while let Some(line) = lines.next() {
        if let Some(what) = line.strip_prefix("assertion `left == right` failed: ") {
            let mut value = |side: &str| {
                let line = lines.next_if(|l| l.trim_start().starts_with(side));
                line.map_or("?", |l| l.trim_start()[side.len()..].trim())
            };
            let (gave, wanted) = (value("left:"), value("right:"));
            found.push_str(&format!(
                "error: {what} gave {gave}, but should give {wanted}\n"
            ));
        }
    }
    (!found.is_empty()).then_some(found)
}

/// All files of an exercise together, or the first blank that's still in one of them.
fn read_files(root: &Path, task: &Task) -> Result<String, CheckResult> {
    let mut code = String::new();
    for file in &task.files {
        let source = std::fs::read_to_string(root.join(file)).unwrap_or_default();
        if let Some((line, text)) = blank(&without_comments(&source)) {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let why = format!("line {line} of {name} still has a blank to fill: {text}");
            return Err(CheckResult::because(String::new(), &why));
        }
        code += &source;
    }
    Ok(code)
}

pub fn check(root: &Path, task: &Task) -> CheckResult {
    match &task.check {
        Check::Package { dir } => match read_files(root, task) {
            Ok(code) => check_package(root, dir, &code, &task.rules),
            Err(result) => result,
        },
        Check::Exercise { test, hidden } => {
            let code = match read_files(root, task) {
                Ok(code) => code,
                Err(result) => return result,
            };
            // If it doesn't compile, that comes first: the compiler teaches more than our rules.
            if let Some(problem) = source_problem(&task.rules, &code)
                && cargo(root, &["build", "--bin", &task.name]).ok
            {
                return CheckResult::because(String::new(), &problem);
            }
            check_exercise(root, &task.name, *test, *hidden, &task.rules)
        }
        Check::Milestone { crate_name, test } => {
            check_milestone(&root.join("capstone"), crate_name, test)
        }
    }
}

/// A package: the same stages, in its own directory. Its tests include the examples in its comments.
fn check_package(root: &Path, dir: &Path, code: &str, rules: &Rules) -> CheckResult {
    let here = root.join(dir);
    // Apart from the exercises' own builds, and not among the learner's files.
    let target = root.join("target/packages").join(dir);
    let cargo = |args: &[&str]| {
        let mut command = cargo_command(&here, args);
        command.arg("--offline").env("CARGO_TARGET_DIR", &target);
        command
    };
    let mut output = String::new();
    let build = exec(&mut cargo(&["build"]));
    if !build.ok {
        section(&mut output, "compiler errors", &build.all());
        return CheckResult::failed(output);
    }
    if let Some(problem) = source_problem(rules, code) {
        return CheckResult::because(output, &problem);
    }
    let test = exec(&mut cargo(&["test"]));
    let text = if test.stdout.is_empty() {
        test.all()
    } else {
        test.stdout
    };
    section(&mut output, "tests", &text);
    if !test.ok {
        return CheckResult::failed(output);
    }
    let clippy = exec(&mut cargo(&["clippy", "--all-targets"]));
    if !clippy.stderr.contains("no such command") {
        section(&mut output, "clippy", &clippy.stderr);
        if !clippy.ok {
            return CheckResult::failed(output);
        }
    }
    let (run, stopped) = run_limited(&mut cargo(&["run"]), RUN_LIMIT);
    section(&mut output, "program output", &run.stdout);
    if stopped {
        return CheckResult::because(output, &too_long());
    }
    if !run.ok {
        section(&mut output, "error", &run.stderr);
        return CheckResult::failed(output);
    }
    if let Some(problem) = output_problem(rules, &run.stdout) {
        return CheckResult::because(output, &problem);
    }
    CheckResult {
        ok: true,
        output: format!("✓ All checks passed.\n\n{output}"),
        clippy_clean: clippy.ok && clippy.stderr.trim().is_empty(),
    }
}

fn too_long() -> String {
    format!(
        "still running after {} seconds, so it was stopped. A loop that never ends?",
        RUN_LIMIT.as_secs()
    )
}

fn check_milestone(workspace: &Path, crate_name: &str, test: &str) -> CheckResult {
    let mut output = String::new();
    let build = cargo(workspace, &["build", "-p", crate_name, "--tests"]);
    if !build.ok {
        section(&mut output, "compiler errors", &build.all());
        return CheckResult::failed(output);
    }
    let run = cargo(workspace, &["test", "-p", crate_name, "--test", test]);
    let text = if run.stdout.is_empty() {
        run.all()
    } else {
        run.stdout
    };
    section(&mut output, &format!("milestone tests ({test})"), &text);
    if !run.ok {
        return CheckResult::failed(output);
    }
    let clippy = cargo(workspace, &["clippy", "-p", crate_name]);
    if !clippy.stderr.contains("no such command") {
        section(&mut output, "clippy", &clippy.stderr);
        if !clippy.ok {
            return CheckResult::failed(output);
        }
    }
    CheckResult {
        ok: true,
        output: format!("✓ Milestone passed.\n\n{output}"),
        clippy_clean: clippy.ok && clippy.stderr.trim().is_empty(),
    }
}

/// Build, test, clippy, run. Output shows what matters for the stage that failed (or, on
/// success, clippy's advice and the program's output) without repeating compiler warnings.
fn check_exercise(root: &Path, bin: &str, test: bool, hidden: bool, rules: &Rules) -> CheckResult {
    let mut output = String::new();
    let fail = CheckResult::failed;

    let build = cargo(root, &["build", "--bin", bin]);
    if !build.ok {
        section(&mut output, "compiler errors", &build.all());
        return fail(output);
    }

    if test {
        let target = if hidden {
            format!("{bin}_check")
        } else {
            bin.to_string()
        };
        let test = cargo(root, &["test", "--bin", &target]);
        // The test harness reports on stdout; stderr only matters if the tests didn't build.
        let text = if test.stdout.is_empty() {
            test.all()
        } else {
            test.stdout
        };
        if !hidden {
            section(&mut output, "tests", &text);
        } else if !test.ok {
            match plain_failures(&text) {
                Some(plain) => section(&mut output, "not yet", &plain),
                None => section(&mut output, "trying out your code", &text),
            }
        }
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
    let mut command = if exe.is_file() {
        Command::new(&exe)
    } else {
        let mut cargo = Command::new("cargo");
        cargo.args(["run", "-q", "--bin", bin]);
        cargo
    };
    let (run, stopped) = run_limited(command.current_dir(root), RUN_LIMIT);
    section(&mut output, "program output", &run.all());
    if stopped {
        return CheckResult::because(output, &too_long());
    }
    if !run.ok {
        return fail(output);
    }
    if let Some(problem) = output_problem(rules, &run.stdout) {
        return CheckResult::because(output, &problem);
    }

    CheckResult {
        ok: true,
        output: format!("✓ All checks passed.\n\n{output}"),
        clippy_clean: clippy.ok && clippy.stderr.trim().is_empty(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanks_are_found_but_not_in_comments_or_names() {
        let find = |s: &str| blank(&without_comments(s)).map(|b| b.0);
        assert_eq!(find("// __\nlet x = __;"), Some(2));
        assert_eq!(find("println!(\"__ months\", 12);"), Some(1));
        assert_eq!(find(r#"let s = "Ru\x73__!";"#), Some(1));
        assert_eq!(find("/* a /* __ */\n__ */ let x = 1;"), None);
        assert_eq!(find("let my__name = 1; __private();"), None);
        assert_eq!(find("let url = \"http://a\"; // __"), None);
        assert_eq!(find("let q = '\"'; // __"), None);
        assert_eq!(find("let r = r#\"a \" // \"#; // __"), None);
        assert_eq!(find("let r = r\"\\\"; __"), Some(1));
    }

    #[test]
    fn a_pattern_listed_twice_must_be_there_twice() {
        let rules = Rules {
            require: vec!["impl A".into(), "impl A".into()],
            rule: Some("two impls".into()),
            ..Rules::default()
        };
        assert!(source_problem(&rules, "impl A {} // impl A").is_some());
        assert!(source_problem(&rules, "impl A {} impl   A {}").is_none());
    }

    #[test]
    fn hidden_failures_are_put_in_plain_words() {
        let out = "thread 'main' panicked at checks/a.rs:3:5:\nassertion `left == right` failed: double(2)\n  left: 5\n right: 4\n";
        let plain = plain_failures(out).unwrap();
        assert_eq!(plain, "error: double(2) gave 5, but should give 4\n");
        assert!(plain_failures("attempt to add with overflow").is_none());
    }

    #[test]
    #[cfg(unix)]
    fn endless_programs_are_stopped() {
        let start = Instant::now();
        let mut yes = Command::new("sh");
        yes.args(["-c", "while :; do echo y; done"]);
        let (out, stopped) = run_limited(&mut yes, Duration::from_millis(300));
        assert!(stopped && !out.ok);
        assert!(!out.stdout.is_empty() && out.stdout.len() as u64 <= OUTPUT_LIMIT);
        assert!(start.elapsed() < Duration::from_secs(3));
    }
}
