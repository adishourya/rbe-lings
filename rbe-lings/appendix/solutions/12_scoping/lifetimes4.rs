struct Scoreboard {
    scores: Vec<u32>,
}

impl Scoreboard {
    fn add(&mut self, score: u32) {
        self.scores.push(score);
    }

    fn best(&self) -> &u32 {
        let mut best = &self.scores[0];
        for s in &self.scores {
            if s > best {
                best = s;
            }
        }
        best
    }

    // Elided form of `fn latest<'a>(&'a self, n: usize) -> &'a [u32]`.
    fn latest(&self, n: usize) -> &[u32] {
        &self.scores[self.scores.len() - n..]
    }
}

fn beat_the_record() -> Vec<u32> {
    let mut board = Scoreboard {
        scores: vec![3, 9, 4],
    };
    // Dereferencing copies the `u32` out, and the borrow of `board` ends on this line.
    let record = *board.best();
    board.add(1);
    board.add(record + 1);
    board.latest(2).to_vec()
}

fn main() {
    println!("{:?}", beat_the_record());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latest_scores() {
        let board = Scoreboard {
            scores: vec![1, 2, 3, 4],
        };
        assert_eq!(board.latest(2), [3, 4]);
        assert_eq!(board.latest(0), []);
        assert_eq!(*board.best(), 4);
    }

    #[test]
    fn record() {
        assert_eq!(beat_the_record(), [1, 10]);
    }
}
