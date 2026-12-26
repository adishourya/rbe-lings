//! When to exchange the saves with the learner's other computers, and what to say about it.
//!
//! The network is only ever used in the background, except on leaving. Newer work from another
//! computer changes the exercise files, so it's taken over only on the menu: by itself before
//! anything was opened, later when the learner asks for it.

use super::{App, Screen};
use crate::save;
use crate::sync::{Answer, Report, Sync, Unsent};
use crate::theme;
use anyhow::Result;
use ratatui::style::{Color, Style};
use ratatui::text::Span;
use std::time::{Duration, Instant};

/// How long after a problem to try again.
const RETRY: Duration = Duration::from_secs(120);

/// What became of the exercise that just passed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Upload {
    #[default]
    None,
    Sending,
    Sent,
    Failed,
}

#[derive(Default)]
pub struct Syncing {
    pub(super) upload: Upload,
    /// `None` unless the learner connected a repository with `rbe sync`.
    sync: Option<Sync>,
    /// Why a connected repository can't be used.
    off: Option<String>,
    /// The other computer whose newer work waits.
    newer: Option<String>,
    /// What isn't in the repository yet.
    unsent: Unsent,
    problem: Option<String>,
    last_try: Option<Instant>,
    /// Something was opened since the start: files may be in use.
    started: bool,
    /// The learner asked for it.
    wanted: bool,
    /// The last push failed. The check after it only finds out why.
    push_failed: bool,
}

impl App {
    /// Connects to the repository, if there is one, and asks it for news in the background.
    pub(super) fn open_sync(&mut self) {
        let s = &mut self.syncing;
        match Sync::open(&self.course.root.join(save::DIR)) {
            Ok(sync) => (s.sync, s.off) = (sync, None),
            Err(e) => s.off = Some(format!("{e:#}")),
        }
        self.ask_for_news();
    }

    pub fn syncs(&self) -> bool {
        self.syncing.sync.is_some()
    }

    fn ask_for_news(&mut self) {
        let s = &mut self.syncing;
        if let Some(sync) = &mut s.sync {
            s.last_try = Some(Instant::now());
            sync.check_soon();
        }
    }

    /// The learner chose the row on the menu.
    pub(super) fn sync_chosen(&mut self) {
        if !self.syncs() {
            self.open_sync(); // it may have been connected, or the other window closed, meanwhile
        }
        if self.syncs() {
            self.syncing.wanted = true;
            if !self.syncing.sync.as_ref().is_some_and(Sync::busy) {
                self.ask_for_news();
            }
        } else {
            let text = self.why_not_synced();
            self.message = Some((text, theme::info()));
        }
    }

    pub fn why_not_synced(&self) -> String {
        match &self.syncing.off {
            Some(why) => format!("Not synced: {why}."),
            None => {
                "Make a private GitHub repository, then run: rbe sync setup YOUR-NAME/REPOSITORY"
                    .into()
            }
        }
    }

    /// Sends the exercise that just passed, without waiting for it.
    pub(super) fn push_soon(&mut self) {
        let what = format!("passed {}", self.course.steps[self.idx].key());
        let Some(sync) = &mut self.syncing.sync else {
            return;
        };
        self.syncing.upload = Upload::Sending;
        if let Err(e) = sync.push_soon(&what) {
            self.syncing.upload = Upload::Failed;
            self.syncing.problem = Some(format!("{e:#}"));
        }
    }

    /// The results show how the upload went. If they're closed already, say it at the bottom,
    /// after whatever else is there.
    pub(super) fn uploaded(&mut self, worked: bool) {
        let before = self.syncing.upload;
        if before == Upload::None || before == Upload::Sent {
            return;
        }
        let (now, text, colour) = if worked {
            (Upload::Sent, "Save uploaded.", theme::good())
        } else {
            (
                Upload::Failed,
                "Not uploaded, will try again.",
                theme::gold(),
            )
        };
        self.syncing.upload = now;
        if self.results.is_none() && self.screen != Screen::Title && before != now {
            self.message = Some(match self.message.take() {
                Some((other, colour)) => (format!("{other} {text}"), colour),
                None => (text.into(), colour),
            });
        }
    }

    /// For the results: the text, and whether it's done.
    pub(super) fn upload_note(&self) -> Option<(&'static str, Color)> {
        match self.syncing.upload {
            Upload::None => None,
            Upload::Sending => Some(("uploading…", theme::dim())),
            Upload::Sent => Some(("uploaded ✓", theme::good())),
            Upload::Failed => Some(("not uploaded, will try again", theme::gold())),
        }
    }

    /// Counts what isn't in the repository yet. Reads files, so not for every frame.
    pub(super) fn count_unsent(&mut self) {
        if let Some(sync) = &self.syncing.sync {
            self.syncing.unsent = sync.unsent().unwrap_or_default();
        }
    }

    /// Called every loop iteration: takes the answers from the background.
    pub(super) fn tick_sync(&mut self) {
        if self.screen != Screen::Title {
            self.syncing.started = true;
        }
        let s = &mut self.syncing;
        let Some(sync) = &mut s.sync else {
            return;
        };
        let Some(answer) = sync.poll() else {
            let waited = s.last_try.is_none_or(|t| t.elapsed() > RETRY);
            if s.problem.is_some() && waited && !sync.busy() {
                self.ask_for_news();
            }
            return;
        };
        match answer {
            Answer::Pushed(Ok(())) => {
                (s.problem, s.push_failed) = (None, false);
                if std::mem::take(&mut s.wanted) && self.screen == Screen::Title {
                    self.message = Some(("Synced.".into(), theme::good()));
                }
                self.uploaded(true);
            }
            Answer::Pushed(Err(e)) => {
                // No connection, or another computer was first? A check tells.
                (s.problem, s.push_failed) = (Some(format!("{e:#}")), true);
                self.ask_for_news();
                self.uploaded(false);
            }
            Answer::Fetched(Ok(())) => self.news_arrived(),
            Answer::Fetched(Err(e)) => {
                (s.problem, s.push_failed) = (Some(format!("{e:#}")), false);
                if std::mem::take(&mut s.wanted) {
                    self.message = Some((
                        format!("Saved on this computer, but not synced: {e:#}."),
                        theme::gold(),
                    ));
                }
            }
        }
        self.count_unsent();
    }

    fn news_arrived(&mut self) {
        let s = &mut self.syncing;
        let Some(sync) = &mut s.sync else {
            return;
        };
        s.newer = sync.newer();
        let failed_before = std::mem::take(&mut s.push_failed);
        if sync.busy() {
            return; // a pass is being sent; its answer comes next
        }
        if let Some(who) = &s.newer {
            s.problem = None;
            let menu = self.screen == Screen::Title
                && self.leaving.is_none()
                && self.checking.is_none()
                && self.confirm_delete.is_none();
            if !menu || (s.started && !s.wanted) {
                if !menu {
                    self.message = Some((
                        format!("Newer work from {who}. To get it: esc for the menu, then Sync."),
                        theme::info(),
                    ));
                }
                return;
            }
        } else if failed_before && !s.wanted {
            return; // the same push would fail again: later
        }
        let had_news = s.newer.is_some();
        let result = self.exchange(|sync, apply| sync.settle(apply));
        match result {
            Ok(None) => {}
            Ok(Some((report, push))) => {
                self.syncing.problem = None;
                if had_news {
                    let row = self.title_row;
                    self.show_title(); // progress, saves and what to practise may be different
                    self.title_row = row.min(self.title_entries.len() - 1);
                }
                let done = !push && std::mem::take(&mut self.syncing.wanted);
                if had_news || done {
                    self.tell(&report);
                }
            }
            Err(e) => {
                self.syncing.wanted = false;
                self.syncing.problem = Some(format!("{e:#}"));
                self.message = Some((format!("Not synced: {e:#}."), theme::gold()));
            }
        }
    }

    /// Saves, lets `how` merge, and takes over the result. `None` if it couldn't even be saved.
    fn exchange<T: Received>(
        &mut self,
        how: impl FnOnce(&mut Sync, &mut dyn FnMut() -> Result<()>) -> Result<T>,
    ) -> Result<Option<T>> {
        self.message = None;
        self.save();
        if self.message.is_some() {
            return Ok(None); // that message matters more
        }
        let (Some(sync), Some(saves)) = (&mut self.syncing.sync, &mut self.saves) else {
            return Ok(None);
        };
        let result = how(sync, &mut || saves.reopen())?;
        self.syncing.newer = None;
        if result.received() {
            self.reload();
        }
        Ok(Some(result))
    }

    fn tell(&mut self, report: &Report) {
        self.message = Some(match report.conflicts.len() {
            0 if report.received => (
                "Synced: got newer work from another computer.".into(),
                theme::good(),
            ),
            0 => ("Synced.".into(), theme::good()),
            n => (
                format!(
                    "Synced. Changed on both computers: {n} file(s). The other version is in .rbe-saves/{}.",
                    report.conflicts[0]
                ),
                theme::gold(),
            ),
        });
    }

    /// Exchanges the saves and waits for it: on leaving, and for `rbe sync`.
    pub fn sync_now(&mut self) -> bool {
        match self.exchange(|sync, apply| sync.run(apply)) {
            Ok(None) => false,
            Ok(Some(report)) => {
                self.syncing.problem = None;
                self.tell(&report);
                true
            }
            Err(e) => {
                self.message = Some((
                    format!(
                        "Saved on this computer, but not synced: {e:#}.\nBefore you go on at another computer, run `rbe sync` here."
                    ),
                    theme::gold(),
                ));
                false
            }
        }
    }

    /// The row on the menu.
    pub(super) fn sync_line(&self) -> Vec<Span<'static>> {
        let s = &self.syncing;
        let (text, colour): (String, Color) = match &s.sync {
            None if s.off.is_some() => ("another rbe window does that".into(), theme::dim()),
            None => ("not connected; enter shows how".into(), theme::dim()),
            Some(sync) => {
                if let Some(who) = &s.newer {
                    (
                        format!("newer work from {who}, press enter to get it"),
                        theme::info(),
                    )
                } else if sync.busy() {
                    ("checking for newer work…".into(), theme::dim())
                } else if s.problem.is_some() {
                    let what = match s.unsent.to_string() {
                        what if what.is_empty() => String::new(),
                        what => format!("not uploaded yet: {what} · "),
                    };
                    (
                        format!("{what}couldn't sync, will try again"),
                        theme::gold(),
                    )
                } else if !s.unsent.is_empty() {
                    (format!("not uploaded yet: {}", s.unsent), theme::gold())
                } else {
                    let ago = sync
                        .last_synced()
                        .map_or("".into(), |t| format!(" {}", ago(t)));
                    (format!("up to date, synced{ago}"), theme::dim())
                }
            }
        };
        vec![
            Span::raw("Sync  "),
            Span::styled(text, Style::new().fg(colour)),
        ]
    }

    /// For the question before leaving: only if the work here can't be reached from elsewhere.
    pub(super) fn unsent_warning(&self) -> Option<String> {
        let s = &self.syncing;
        (s.sync.is_some() && s.problem.is_some() && !s.unsent.is_empty())
            .then(|| format!("Not uploaded yet: {}. Leaving tries once more.", s.unsent))
    }
}

/// Whether a sync changed something here.
trait Received {
    fn received(&self) -> bool;
}

impl Received for Report {
    fn received(&self) -> bool {
        self.received
    }
}

impl Received for (Report, bool) {
    fn received(&self) -> bool {
        self.0.received
    }
}

fn ago(time: Duration) -> String {
    let minutes = time.as_secs() / 60;
    let (n, unit) = match minutes {
        0 => return "just now".into(),
        1..60 => (minutes, "minute"),
        60..1440 => (minutes / 60, "hour"),
        _ => (minutes / 1440, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}
