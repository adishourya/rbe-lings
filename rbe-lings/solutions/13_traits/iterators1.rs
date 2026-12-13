// Practises: implementing `Iterator` with `next`, then using the adapters it gives you for free.
// RBE: Traits → Iterators
//
// The Collatz sequence: from n, go to n / 2 if n is even, else to 3n + 1; stop after reaching 1.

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

    // Only `next` is required; `take`, `skip`, `count`, `max`, `collect`... all build on it.
    fn next(&mut self) -> Option<u64> {
        if self.done {
            return None;
        }
        let value = self.curr;
        if value == 1 {
            // Yield the 1, but remember to stop next time.
            self.done = true;
        } else if value.is_multiple_of(2) {
            self.curr = value / 2;
        } else {
            self.curr = 3 * value + 1;
        }
        Some(value)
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
