use std::fmt;
use std::ops::{AddAssign, Deref};

// A local type: now *we* own one side of every impl below, so the orphan rule is satisfied.
// It's a zero-cost wrapper: same layout as the `Vec`.
struct Scoreboard(Vec<(String, u32)>);

impl From<Vec<(String, u32)>> for Scoreboard {
    fn from(rows: Vec<(String, u32)>) -> Self {
        Scoreboard(rows)
    }
}

// Deref to the slice, not the `Vec`: callers get read access but can't `push` behind
// `AddAssign`'s back. (No `DerefMut`, for the same reason.)
impl Deref for Scoreboard {
    type Target = [(String, u32)];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// One line per player, highest score first (ties: alphabetical), like "ana: 12".
impl fmt::Display for Scoreboard {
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
impl AddAssign<(&str, u32)> for Scoreboard {
    fn add_assign(&mut self, (name, points): (&str, u32)) {
        match self.0.iter_mut().find(|(n, _)| n == name) {
            Some((_, total)) => *total += points,
            None => self.0.push((name.to_string(), points)),
        }
    }
}

fn build() -> Scoreboard {
    let mut board = Scoreboard::from(vec![("bo".to_string(), 5)]);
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
