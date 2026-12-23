//! What a save remembers besides which steps are done: time, tries, stars, badges, practice days
//! and which version of each page was read. Everything here is arithmetic; drawing and storing are
//! elsewhere.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// One go at an exercise, from first opening it to passing. Resetting a solved exercise starts
/// another.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attempt {
    /// Time with the exercise open, not counting breaks.
    pub seconds: u32,
    /// Submits that didn't pass.
    pub fails: u32,
    pub hint: bool,
    /// Looked at the reference solution.
    pub peeked: bool,
}

impl Attempt {
    /// 3 stars with at most two failed submits, 2 with more, 1 after looking at the solution. Time
    /// and hints never cost a star.
    pub fn stars(&self) -> u32 {
        match self {
            Attempt { peeked: true, .. } => 1,
            Attempt { fails: 0..=2, .. } => 3,
            _ => 2,
        }
    }

    pub fn better_than(&self, other: &Attempt) -> bool {
        (self.stars(), other.fails, other.seconds) > (other.stars(), self.fails, self.seconds)
    }

    /// Worth practising again some days later.
    fn was_hard(&self) -> bool {
        self.fails >= 3 || self.peeked || self.hint
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskStats {
    pub clears: u32,
    pub last_day: Option<i64>,
    /// The attempt going on now, if any. A solved exercise has none until it's reset.
    pub attempt: Option<Attempt>,
    pub last: Option<Attempt>,
    pub best: Option<Attempt>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    /// Days (since 1970, local time) on which something passed.
    pub days: BTreeSet<i64>,
    /// Pages that were read, and have changed since.
    pub updated: BTreeSet<String>,
    /// How often each badge was earned.
    pub badges: BTreeMap<String, u32>,
    /// The version of each page that was read.
    pub pages: BTreeMap<String, String>,
    /// By step key, e.g. `exercise:enums1`.
    pub tasks: BTreeMap<String, TaskStats>,
}

pub struct Badge {
    pub id: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub what: &'static str,
}

pub const BADGES: [Badge; 7] = [
    Badge {
        id: "first-try",
        icon: "◎",
        name: "Bullseye",
        what: "passed on the first submit",
    },
    Badge {
        id: "no-hint",
        icon: "✧",
        name: "On my own",
        what: "solved without the hint or the solution",
    },
    Badge {
        id: "persistent",
        icon: "♦",
        name: "Never gave up",
        what: "solved after 5 or more failed submits",
    },
    Badge {
        id: "clippy-clean",
        icon: "✓",
        name: "Clippy approves",
        what: "passed without a single clippy remark",
    },
    Badge {
        id: "again",
        icon: "↻",
        name: "Still got it",
        what: "solved an exercise again after practising",
    },
    Badge {
        id: "chapter",
        icon: "▣",
        name: "Chapter closed",
        what: "solved every exercise of a chapter",
    },
    Badge {
        id: "milestone",
        icon: "◆",
        name: "Builder",
        what: "finished a capstone milestone",
    },
];

/// What changed when an exercise passed.
#[derive(Clone, Debug, PartialEq)]
pub struct Cleared {
    pub attempt: Attempt,
    /// The best attempt before this one.
    pub previous_best: Option<Attempt>,
    pub is_best: bool,
    pub badges: Vec<&'static str>,
}

impl Stats {
    pub fn task(&self, key: &str) -> Option<&TaskStats> {
        self.tasks.get(key)
    }

    /// The running attempt, for changing it.
    pub fn attempt_mut(&mut self, key: &str) -> Option<&mut Attempt> {
        self.tasks.get_mut(key)?.attempt.as_mut()
    }

    /// Starts an attempt unless one is already going on.
    pub fn begin(&mut self, key: &str) {
        let task = self.tasks.entry(key.to_string()).or_default();
        task.attempt.get_or_insert_default();
    }

    /// Records a pass. `None` if no attempt was going on: the exercise had already passed.
    pub fn clear(&mut self, key: &str, today: i64, clippy_clean: bool) -> Option<Cleared> {
        let task = self.tasks.get_mut(key)?;
        let attempt = task.attempt.take()?;
        let previous_best = task.best.clone();
        let is_best = previous_best
            .as_ref()
            .is_none_or(|b| attempt.better_than(b));
        if is_best {
            task.best = Some(attempt.clone());
        }
        task.last = Some(attempt.clone());
        task.last_day = Some(today);
        task.clears += 1;
        let again = task.clears > 1;
        self.days.insert(today);

        let mut badges = Vec::new();
        let mut earn = |on: bool, id: &'static str| {
            if on {
                badges.push(id);
            }
        };
        earn(attempt.fails == 0 && !attempt.peeked, "first-try");
        earn(!attempt.hint && !attempt.peeked, "no-hint");
        earn(attempt.fails >= 5 && !attempt.peeked, "persistent");
        earn(clippy_clean, "clippy-clean");
        earn(again, "again");
        for id in &badges {
            self.earn(id);
        }
        Some(Cleared {
            attempt,
            previous_best,
            is_best,
            badges,
        })
    }

    pub fn earn(&mut self, id: &str) {
        *self.badges.entry(id.to_string()).or_default() += 1;
    }

    /// Stars of a solved step, or `None` if it was solved before stats were kept.
    pub fn stars(&self, key: &str) -> Option<u32> {
        Some(self.task(key)?.best.as_ref()?.stars())
    }

    /// Whether an exercise that was hard last time is worth doing again: 3 days after the first
    /// pass, then 7, then 21.
    pub fn due(&self, key: &str, today: i64) -> bool {
        let Some(t) = self.task(key) else {
            return false;
        };
        let (Some(last), Some(day), None) = (&t.last, t.last_day, &t.attempt) else {
            return false;
        };
        let wait = match t.clears {
            1 => 3,
            2 => 7,
            3 => 21,
            _ => return false,
        };
        last.was_hard() && today - day >= wait
    }

    /// Days in a row up to today. Today doesn't have to be done yet.
    pub fn streak(&self, today: i64) -> u32 {
        let start = if self.days.contains(&today) {
            today
        } else {
            today - 1
        };
        (0..)
            .take_while(|i| self.days.contains(&(start - i)))
            .count() as u32
    }

    pub fn seconds(&self) -> u32 {
        let of = |a: &Option<Attempt>| a.as_ref().map_or(0, |a| a.seconds);
        self.tasks
            .values()
            .map(|t| {
                let best = if t.best == t.last { 0 } else { of(&t.best) };
                of(&t.last) + best + of(&t.attempt)
            })
            .sum()
    }
}

/// XP for one solved step: 10 per star, 50 per star for a milestone. Without stats it counts as 2
/// stars.
pub fn xp(stars: Option<u32>, milestone: bool) -> u32 {
    stars.unwrap_or(2) * if milestone { 50 } else { 10 }
}

/// The rank for having reached this chapter (its number in the title; `None` once all is done).
pub fn rank(chapter: Option<u32>) -> &'static str {
    match chapter {
        None => "Honorary Crab",
        Some(0..=1) => "Newcomer",
        Some(2) => "Loop Rider",
        Some(3) => "File Wrangler",
        Some(4) => "Careful Borrower",
        Some(5) => "Proud Owner",
        Some(6..=7) => "Pattern Reader",
        Some(8..=9) => "Error Whisperer",
        Some(10..=11) => "Trait Tamer",
        Some(12..=13) => "Closure Crafter",
        Some(14) => "Pointer Pilot",
        Some(15) => "Thread Herder",
        Some(16) => "Crate Captain",
        Some(17) => "Lock Keeper",
        Some(18..=20) => "Unsafe Wizard",
        Some(21) => "Memory Mason",
        Some(22..=23) => "Tensor Smith",
        Some(_) => "Core Commander",
    }
}

/// "42 s", "4 min 12 s", "1 h 5 min".
pub fn format_seconds(s: u32) -> String {
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min {} s", s / 60, s % 60),
        _ => format!("{} h {} min", s / 3600, s % 3600 / 60),
    }
}

/// A short fingerprint of a page's text (FNV-1a), to notice that it changed. Line breaks and
/// spacing don't count.
pub fn fingerprint(text: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for word in text.split_whitespace() {
        for b in word.bytes().chain([b' ']) {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
    }
    format!("{h:016x}")
}

/// Today as a day number, in local time where the system's `date` can tell the offset.
pub fn today() -> i64 {
    use std::sync::OnceLock;
    static OFFSET: OnceLock<i64> = OnceLock::new();
    let offset = *OFFSET.get_or_init(|| {
        let out = std::process::Command::new("date").arg("+%z").output();
        let text = out
            .ok()
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .unwrap_or_default();
        parse_offset(text.trim()).unwrap_or(0)
    });
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    (now + offset).div_euclid(86_400)
}

/// "+0530" as seconds.
fn parse_offset(s: &str) -> Option<i64> {
    let sign = match s.get(..1)? {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let hours: i64 = s.get(1..3)?.parse().ok()?;
    let minutes: i64 = s.get(3..5)?.parse().ok()?;
    Some(sign * (hours * 3600 + minutes * 60))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attempt(fails: u32, seconds: u32, hint: bool, peeked: bool) -> Attempt {
        Attempt {
            seconds,
            fails,
            hint,
            peeked,
        }
    }

    fn pass(s: &mut Stats, a: Attempt, day: i64) -> Cleared {
        s.begin("x");
        *s.attempt_mut("x").unwrap() = a;
        s.clear("x", day, false).unwrap()
    }

    #[test]
    fn hints_and_time_cost_no_stars() {
        assert_eq!(attempt(2, 90_000, true, false).stars(), 3);
        assert_eq!(attempt(3, 5, false, false).stars(), 2);
        assert_eq!(attempt(0, 5, false, true).stars(), 1);
    }

    #[test]
    fn best_is_kept_and_a_second_submit_does_not_count() {
        let mut s = Stats::default();
        let first = pass(&mut s, attempt(4, 300, false, false), 10);
        assert!(first.is_best && first.previous_best.is_none());
        assert_eq!(s.clear("x", 10, false), None, "nothing was going on");
        let second = pass(&mut s, attempt(1, 500, false, false), 10);
        assert!(second.is_best, "more stars beat less time");
        let third = pass(&mut s, attempt(1, 600, false, false), 10);
        assert!(!third.is_best);
        assert_eq!(s.stars("x"), Some(3));
        assert_eq!(s.task("x").unwrap().clears, 3);
    }

    #[test]
    fn only_hard_exercises_come_back() {
        let mut s = Stats::default();
        pass(&mut s, attempt(4, 300, false, false), 100);
        assert!(!s.due("x", 102));
        assert!(s.due("x", 103));
        s.begin("x");
        assert!(!s.due("x", 103), "it's being practised right now");
        pass(&mut s, attempt(3, 100, false, false), 103);
        assert!(!s.due("x", 109));
        assert!(s.due("x", 110));
        pass(&mut s, attempt(0, 50, false, false), 110);
        assert!(!s.due("x", 1000), "it was easy this time");
    }

    #[test]
    fn a_streak_survives_until_the_end_of_the_next_day() {
        let s = Stats {
            days: [5, 7, 8, 9].into(),
            ..Stats::default()
        };
        assert_eq!((s.streak(9), s.streak(10), s.streak(11)), (3, 3, 0));
    }

    #[test]
    fn small_helpers() {
        assert_eq!(format_seconds(252), "4 min 12 s");
        assert_eq!(parse_offset("+0530"), Some(19_800));
        assert_eq!(parse_offset("-0100"), Some(-3600));
        assert_eq!(parse_offset(""), None);
        assert_eq!(fingerprint("a  b\nc"), fingerprint("a b c "));
        assert_ne!(fingerprint("a b"), fingerprint("ab"));
    }
}
