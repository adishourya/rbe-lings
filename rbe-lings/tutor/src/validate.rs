//! Proves the exercises: each one is rejected as it starts out and accepted with its solution, by
//! the check the learner uses. Works on throwaway copies of the course.
//! Only chapters 1 to 16. Run with: `cargo test -- --ignored every_exercise`

use crate::app::save_tests::Copy;
use crate::check::check;
use crate::course::{Course, StepKind, Task};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const COPIES: usize = 6;

/// Whether a chapter is one of ours: "1 · Values" to "16 · Macros".
fn ours(chapter: &str) -> bool {
    let number = chapter.split(' ').next().and_then(|n| n.parse().ok());
    number.is_some_and(|n: u32| n <= 16)
}

#[test]
#[ignore = "builds every exercise twice, about a minute"]
fn every_exercise_starts_wrong_and_has_a_solution_that_passes() {
    let only = std::env::var("ONLY").ok();
    let first = Copy::new("validate-0");
    let tasks = |course: &Course| -> Vec<Task> {
        let steps = course.steps.iter();
        let steps = steps.filter(|s| ours(&course.chapters[s.chapter]));
        let tasks = steps.filter_map(|s| match &s.kind {
            StepKind::Task(t) => Some(t.clone()),
            StepKind::Read { .. } => None,
        });
        tasks
            .filter(|t| !t.is_milestone())
            .filter(|t| {
                only.as_ref()
                    .is_none_or(|o| o.split(',').any(|o| o == t.name))
            })
            .collect()
    };
    let all = tasks(&Course::load(&first.root()).unwrap());
    let next = AtomicUsize::new(0);
    let problems = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for c in 0..COPIES {
            let (all, next, problems) = (&all, &next, &problems);
            s.spawn(move || {
                let copy = Copy::new(&format!("validate-copy-{c}"));
                let root = copy.root();
                // The steps of a project build on each other: one copy does them all, in order.
                let projects = all.iter().filter(|t| c == 0 && t.is_milestone());
                let exercises =
                    std::iter::from_fn(|| all.get(next.fetch_add(1, Ordering::Relaxed)))
                        .filter(|t| !t.is_milestone());
                for t in projects.chain(exercises) {
                    let start = check(&root, t);
                    if std::env::var("SHOW").is_ok() {
                        println!("=== {} ===\n{}", t.name, start.output);
                    }
                    let say = |what: &str, output: &str| {
                        let text = format!("### {}: {what}\n{output}", t.name);
                        problems.lock().unwrap().push(text);
                    };
                    if start.ok {
                        say("the start already passes", "");
                    }
                    for (file, solution) in t.files.iter().zip(&t.solutions) {
                        std::fs::copy(root.join(solution), root.join(file)).unwrap();
                    }
                    let solved = check(&root, t);
                    if !solved.ok {
                        say("the solution fails", &solved.output);
                    }
                }
            });
        }
    });
    let problems = problems.into_inner().unwrap();
    println!("{} exercises checked", all.len());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
