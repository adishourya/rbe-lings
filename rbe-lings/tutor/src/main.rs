//! `rbe`: a terminal tutor for Rust by Example. Read a page, try its exercise, submit, move on.

mod app;
mod check;
mod course;
mod highlight;
mod markdown;
mod reset;
mod save;
mod stats;
mod theme;
#[cfg(test)]
mod validate;

use anyhow::Result;
use app::{Action, App};
use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::process::Command;
use std::time::{Duration, Instant};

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
            let file = root.join(course::PROGRESS_FILE);
            let old = file.with_extension("old.toml");
            match std::fs::rename(&file, &old) {
                Ok(()) => println!("Progress reset. The old one is in {}.", old.display()),
                Err(_) => println!("There was no progress to reset."),
            }
            println!(
                "Your solutions are untouched. To start afresh with the original exercises, pick an empty save in `rbe`."
            );
            return Ok(());
        }
        Some(_) => {
            println!("{USAGE}");
            return Ok(());
        }
    }

    let mut app = App::new(course::Course::load(&root)?);
    app.open_saves();
    app.show_title();
    let mut terminal = ratatui::init();
    let result = (|| -> Result<()> {
        loop {
            app.tick();
            terminal.draw(|f| app.draw(f))?;
            if !event::poll(app.frame())? {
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
                Action::Quit => {
                    app.quit();
                    return Ok(());
                }
                Action::Edit(path) => {
                    ratatui::restore();
                    let editor = std::env::var("VISUAL")
                        .or_else(|_| std::env::var("EDITOR"))
                        .unwrap_or_else(|_| "vi".into());
                    // Through `sh` so editors configured with arguments ("code -w") work.
                    let editing = Command::new("sh")
                        .args(["-c", &format!("{editor} \"$1\""), "sh"])
                        .arg(&path)
                        // Editors look for the course's settings (`.helix/`) from here.
                        .current_dir(&root)
                        .spawn();
                    let worked = editing.map_or(Duration::ZERO, |child| wait_for(child, &app));
                    terminal = ratatui::init();
                    // Some terminals don't answer the question this asks; no reason to stop.
                    let _ = terminal.clear();
                    app.after_edit(worked);
                }
            }
        }
    })();
    ratatui::restore();
    result
}

/// Waits for the editor to close. Returns how long it was in use: a long time without the file
/// changing counts as a break.
fn wait_for(mut editor: std::process::Child, app: &App) -> Duration {
    let mut worked = Duration::ZERO;
    let mut seen = app.edited_at();
    let (mut last, mut active) = (Instant::now(), Instant::now());
    while let Ok(None) = editor.try_wait() {
        std::thread::sleep(Duration::from_millis(50));
        let now = app.edited_at();
        if now != seen {
            seen = now;
            active = Instant::now();
        }
        if active.elapsed() < app::IDLE_IN_EDITOR {
            worked += last.elapsed();
        }
        last = Instant::now();
    }
    worked
}
