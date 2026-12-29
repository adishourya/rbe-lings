// Practises: lifetimes on methods: a reference returned from a `&self` method borrows `self`, and
// keeps it borrowed for as long as the reference is used.
// RBE: Scoping rules → Lifetimes → Methods

struct Scoreboard {
    scores: Vec<u32>,
}

impl Scoreboard {
    fn add(&mut self, score: u32) {
        self.scores.push(score);
    }

    // With the lifetimes written out, as on the RBE page, this is
    //     fn best<'a>(&'a self) -> &'a u32
    // The result points into `self.scores`, so it is tied to the borrow of `self`.
    fn best(&self) -> &u32 {
        let mut best = &self.scores[0];
        for s in &self.scores {
            if s > best {
                best = s;
            }
        }
        best
    }

    // TODO (1): return the last `n` scores as a slice of `self.scores` (assume `n <= len`).
    // Like `best`, the result borrows from `self`.
    fn latest(&self, n: usize) -> &[u32] {
        todo!()
    }
}

fn beat_the_record() -> Vec<u32> {
    let mut board = Scoreboard {
        scores: vec![3, 9, 4],
    };
    // TODO (2): "cannot borrow `board` as mutable because it is also borrowed as immutable".
    // `record` borrows `board` (through `best`) and is used after `add`, so the shared borrow is
    // still alive when `add` needs a mutable one. We only want the number: make `record` a `u32`
    // instead of a `&u32`, with the smallest change.
    let record = board.best();
    board.add(1);
    board.add(*record + 1);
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
