use std::process::Command;

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    // `output` waits for the child and collects everything it printed. Failing to *start*
    // is an `io::Error`; a program that started and failed is a non-success `status`.
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to execute process: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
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
        assert_eq!(
            run("echo", &["hello", "world"]),
            Ok("hello world".to_string())
        );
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
