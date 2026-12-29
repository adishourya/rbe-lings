// Practises: talking to a child over pipes: `Stdio::piped()` for its stdin/stdout, writing to
// `child.stdin`, closing it (by dropping it) so the child sees end-of-input, then reading
// `child.stdout`.
// RBE: Std misc → Child processes → Pipes
//
// Fill in the `todo!()`s. Careful: if you never close the child's stdin, it waits for more
// input forever, and so does your test.

use std::io::prelude::*;
use std::process::{Command, Stdio};

static PANGRAM: &str = "the quick brown fox jumps over the lazy dog\n";

// TODO: spawn `cat` with piped stdin and stdout, write `input` to it, close its stdin,
// and return everything it writes back.
// `child.stdin.take()` moves the `ChildStdin` out of the `Option`, so it can be dropped early.
fn through_cat(input: &str) -> String {
    todo!()
}

// TODO: the same with this shell script, which reads two lines and prints their sum:
//     sh -c 'read a; read b; echo $((a + b))'
// Send "{a}\n{b}\n", and parse the trimmed output.
fn add_in_shell(a: i64, b: i64) -> i64 {
    todo!()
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
