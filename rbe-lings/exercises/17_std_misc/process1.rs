// Practises: `Command::new(..).args(..).output()` runs a program to completion and captures its
// `status`, `stdout` and `stderr` (as bytes: `String::from_utf8_lossy` makes them text).
// RBE: Std misc → Child processes
//
// Fill in the `todo!()`.

use std::process::Command;

// TODO: run `program` with `args`. If it ran and exited successfully, return its stdout as
// `Ok`; if it exited with a failure status, return its stderr as `Err`. Trim both.
// If it couldn't even start, return `Err(format!("failed to execute process: {e}"))`.
fn run(program: &str, args: &[&str]) -> Result<String, String> {
    todo!()
}

fn main() {
    match run("echo", &["hello", "from", "a", "child"]) {
        Ok(out) => println!("child succeeded and responded with: {out}"),
        Err(err) => println!("child failed: {err}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success() {
        assert_eq!(run("echo", &["hello", "world"]), Ok("hello world".to_string()));
    }

    #[test]
    fn failure() {
        let result = run("sh", &["-c", "echo partial; echo 'it broke' >&2; exit 2"]);
        assert_eq!(result, Err("it broke".to_string()));
    }

    #[test]
    fn cannot_start() {
        let err = run("/no/such/program", &[]).unwrap_err();
        assert!(err.starts_with("failed to execute process"), "got {err:?}");
    }
}
