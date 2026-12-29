// GOAL
//   Practise the orphan rule (E0117: a foreign trait for a foreign type), and the newtype
//   workaround: a local wrapper struct with `From`, `Deref` and the trait impls you wanted.
//
//   A scoreboard is a list of (player, points). Someone gave `Vec<(String, u32)>` a `Display` impl
//   and an `AddAssign` impl directly. Neither `Display`, `AddAssign` nor `Vec` is ours, so both
//   impls are rejected.
//
// DO
//   1. Introduce `struct Scoreboard(Vec<(String, u32)>);` and move both impls onto it.
//   2. Implement `From<Vec<(String, u32)>>` for `Scoreboard`, and `Deref` with
//      `Target = [(String, u32)]` so read-only slice methods (`len`, `iter`, indexing) work on it.
//   3. Update `build` to return a `Scoreboard`. Don't change the tests.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   ana: 7
//   bo: 7
//   cy: 7
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt;
use std::ops::{AddAssign, Deref};

// One line per player, highest score first (ties: alphabetical), like "ana: 12".
impl fmt::Display for Vec<(String, u32)> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut rows: Vec<&(String, u32)> = self.iter().collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        for (name, points) in rows {
            writeln!(f, "{name}: {points}")?;
        }
        Ok(())
    }
}

// `board += ("ana", 3)` adds 3 points to ana, adding her if she's new.
impl AddAssign<(&str, u32)> for Vec<(String, u32)> {
    fn add_assign(&mut self, (name, points): (&str, u32)) {
        match self.iter_mut().find(|(n, _)| n == name) {
            Some((_, total)) => *total += points,
            None => self.push((name.to_string(), points)),
        }
    }
}

fn build() -> Vec<(String, u32)> {
    let mut board = vec![("bo".to_string(), 5)];
    board += ("ana", 7);
    board += ("bo", 2);
    board += ("cy", 7);
    board
}

fn main() {
    print!("{}", build());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_sorted() {
        assert_eq!(build().to_string(), "ana: 7\nbo: 7\ncy: 7\n");
        let mut board = Scoreboard::from(vec![("zed".to_string(), 1)]);
        board += ("amy", 4);
        assert_eq!(board.to_string(), "amy: 4\nzed: 1\n");
    }

    #[test]
    fn reads_like_a_slice() {
        let board = build();
        assert_eq!(board.len(), 3);
        assert_eq!(board[0], ("bo".to_string(), 7));
        assert_eq!(board.iter().map(|(_, p)| p).sum::<u32>(), 21);
        let _: &[(String, u32)] = &board;
    }
}
