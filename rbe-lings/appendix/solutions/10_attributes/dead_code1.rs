#![deny(dead_code)]

#[derive(Debug)]
enum Command {
    Start,
    Stop,
    // Planned for the next release. The `allow` sits on the variant, not the enum, so the lint
    // still catches `Start` or `Stop` if they ever stop being used.
    #[allow(dead_code)]
    Restart,
}

struct Job {
    id: u32,
    command: Command,
    note: &'static str,
}

fn describe(job: &Job) -> String {
    format!("job {}: {:?} ({})", job.id, job.command, job.note)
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
