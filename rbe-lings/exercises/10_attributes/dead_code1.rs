// Practises: the `dead_code` lint and `#[allow(dead_code)]`, used sparingly.
// RBE: Attributes → dead_code
//
// The compiler warns about code that is never used. This crate goes further and makes it an
// error, as some projects do in CI.
//
// TODO: fix each dead-code error, each in the way its comment asks. Real programs should remove
// dead code; `#[allow(dead_code)]` is for code you mean to keep.

#![deny(dead_code)]

#[derive(Debug)]
enum Command {
    Start,
    Stop,
    // Planned for the next release: keep it, and silence the lint for this variant alone.
    Restart,
}

struct Job {
    id: u32,
    command: Command,
    // Written but never read, which also counts as dead. Read it in `describe`.
    note: &'static str,
}

// "job 1: Start (nightly backup)"
fn describe(job: &Job) -> String {
    format!("job {}: {:?}", job.id, job.command)
}

// Left over from an old version. Nobody calls it: delete it.
fn old_helper() -> u32 {
    42
}

fn main() {
    let jobs = [
        Job {
            id: 1,
            command: Command::Start,
            note: "nightly backup",
        },
        Job {
            id: 2,
            command: Command::Stop,
            note: "maintenance",
        },
    ];
    for job in &jobs {
        println!("{}", describe(job));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes() {
        let job = Job {
            id: 7,
            command: Command::Stop,
            note: "maintenance",
        };
        assert_eq!(describe(&job), "job 7: Stop (maintenance)");
    }
}
