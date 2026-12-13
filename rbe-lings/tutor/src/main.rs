//! `rbe`: a terminal tutor for Rust by Example. Read a page, try its exercise, submit, move on.

mod app;
mod check;
mod course;
mod highlight;
mod markdown;
mod reset;

use anyhow::Result;
use app::{Action, App};
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::process::Command;
use std::time::Duration;

const USAGE: &str = "usage: rbe [verify | reset]
  (no args)  start the tutor where you left off
  verify     check course.toml covers every book page and every exercise exactly once
  reset      forget your progress";

fn main() -> Result<()> {
    let root = course::find_root()?;
    match std::env::args().nth(1).as_deref() {
        None => {}
        Some("verify") => {
            let course = course::Course::load(&root)?;
            let problems = course.verify()?;
            for p in &problems {
                eprintln!("✗ {p}");
            }
            if problems.is_empty() {
                println!(
                    "✓ course.toml: {} steps, all pages and exercises covered",
                    course.steps.len()
                );
                return Ok(());
            }
            std::process::exit(1);
        }
        Some("reset") => {
            let _ = std::fs::remove_file(root.join(course::PROGRESS_FILE));
            println!("Progress reset.");
            return Ok(());
        }
        Some(_) => {
            println!("{USAGE}");
            return Ok(());
        }
    }

    let mut app = App::new(course::Course::load(&root)?);
    let mut terminal = ratatui::init();
    let result = (|| -> Result<()> {
        loop {
            app.tick();
            terminal.draw(|f| app.draw(f))?;
            if !event::poll(Duration::from_millis(100))? {
                continue;
            }
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match app.on_key(key) {
                Action::None => {}
                Action::Quit => return Ok(()),
                Action::Edit(path) => {
                    ratatui::restore();
                    let editor = std::env::var("VISUAL")
                        .or_else(|_| std::env::var("EDITOR"))
                        .unwrap_or_else(|_| "vi".into());
                    // Through `sh` so editors configured with arguments ("code -w") work.
                    let _ = Command::new("sh")
                        .args(["-c", &format!("{editor} \"$1\""), "sh"])
                        .arg(&path)
                        .status();
                    terminal = ratatui::init();
                    terminal.clear()?;
                    app.after_edit();
                }
            }
        }
    })();
    ratatui::restore();
    result
}
