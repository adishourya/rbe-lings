use std::process::Command;
use std::time::Instant;

fn exit_code(script: &str) -> Option<i32> {
    let mut child = Command::new("sh").args(["-c", script]).spawn().unwrap();
    // `code` is `None` only if the child was killed by a signal.
    child.wait().unwrap().code()
}

fn run_all(scripts: &[&str]) -> usize {
    // First loop: start everything. `spawn` doesn't wait, so the children run concurrently.
    let children: Vec<_> = scripts
        .iter()
        .map(|s| Command::new("sh").args(["-c", s]).spawn().unwrap())
        .collect();
    // Second loop: wait for each one to finish.
    children
        .into_iter()
        .map(|mut child| child.wait().unwrap())
        .filter(|status| status.success())
        .count()
}

fn main() {
    let start = Instant::now();
    let ok = run_all(&["sleep 0.2", "sleep 0.2", "false"]);
    println!("{ok} succeeded; took {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn codes() {
        assert_eq!(exit_code("true"), Some(0));
        assert_eq!(exit_code("false"), Some(1));
        assert_eq!(exit_code("exit 42"), Some(42));
    }

    #[test]
    fn parallel() {
        let start = Instant::now();
        assert_eq!(
            run_all(&["sleep 0.3", "sleep 0.3", "sleep 0.3 && false"]),
            2
        );
        assert!(
            start.elapsed() < Duration::from_millis(850),
            "the children ran one by one"
        );
    }
}
