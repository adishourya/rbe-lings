use std::io::prelude::*;
use std::process::{Command, Stdio};

static PANGRAM: &str = "the quick brown fox jumps over the lazy dog\n";

// Write `input` to the child, close its stdin, and read what it prints.
fn talk(cmd: &mut Command, input: &str) -> String {
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("couldn't spawn child");
    {
        // `take` moves the pipe out of the child; at the end of this block it is dropped,
        // which closes it: the child now sees end-of-input and can finish.
        let mut stdin = child.stdin.take().unwrap();
        stdin.write_all(input.as_bytes()).unwrap();
    }
    let mut out = String::new();
    child
        .stdout
        .take()
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    // Reap the child so it doesn't linger as a zombie process.
    child.wait().unwrap();
    out
}

fn through_cat(input: &str) -> String {
    talk(&mut Command::new("cat"), input)
}

fn add_in_shell(a: i64, b: i64) -> i64 {
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "read a; read b; echo $((a + b))"]);
    talk(&mut cmd, &format!("{a}\n{b}\n"))
        .trim()
        .parse()
        .unwrap()
}

fn main() {
    print!("cat responded with: {}", through_cat(PANGRAM));
    println!("sh says 2 + 3 = {}", add_in_shell(2, 3));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cat_echoes() {
        assert_eq!(through_cat(PANGRAM), PANGRAM);
        assert_eq!(through_cat(""), "");
    }

    #[test]
    fn shell_adds() {
        assert_eq!(add_in_shell(2, 3), 5);
        assert_eq!(add_in_shell(-40, 2), -38);
    }
}
