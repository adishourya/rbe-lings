// Practises: implementing `Iterator` with `next`, then using the adapters it gives you for free.
// RBE: Traits → Iterators
//
// The Collatz sequence: from n, go to n / 2 if n is even, else to 3n + 1; stop after reaching 1.
// collatz(6) yields 6, 3, 10, 5, 16, 8, 4, 2, 1 and then `None` forever.

struct Collatz {
    curr: u64,
    done: bool,
}

fn collatz(start: u64) -> Collatz {
    Collatz {
        curr: start,
        done: false,
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        // TODO: return the current value and advance `curr`. After yielding 1, set `done` so that
        // every later call returns `None`.
        todo!()
    }
}

fn main() {
    for n in collatz(6) {
        print!("{n} ");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six() {
        assert_eq!(
            collatz(6).collect::<Vec<_>>(),
            [6, 3, 10, 5, 16, 8, 4, 2, 1]
        );
    }

    #[test]
    fn one() {
        assert_eq!(collatz(1).collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn adapters() {
        assert_eq!(collatz(27).count(), 112);
        assert_eq!(collatz(27).max(), Some(9232));
        assert_eq!(collatz(7).skip(2).take(3).collect::<Vec<_>>(), [11, 34, 17]);
    }
}
