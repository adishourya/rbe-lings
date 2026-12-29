// Practises: `thread::spawn` with a `move` closure, keeping the `JoinHandle`s, and `join` to wait
// for each thread and get its return value.
// RBE: Std misc → Threads
//
// TODO (1): `spawn_squares` doesn't compile: the closure borrows `i`, but the thread may outlive
// this loop iteration. Make the closure take ownership of what it uses.
// TODO (2): fill in `total_len`.

const NTHREADS: u32 = 10;

// Spawn one thread per `i` in 0..n; thread `i` returns i * i. Results in order of `i`.
fn spawn_squares(n: u32) -> Vec<u32> {
    let mut children = vec![];
    for i in 0..n {
        children.push(std::thread::spawn(|| i * i));
    }
    children.into_iter().map(|c| c.join().unwrap()).collect()
}

// Spawn one thread per word, *moving* the word into it; each thread returns its word's length.
// Join them all and return the sum.
fn total_len(words: Vec<String>) -> usize {
    todo!()
}

fn main() {
    println!("{:?}", spawn_squares(NTHREADS));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(spawn_squares(NTHREADS), [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]);
    }

    #[test]
    fn lengths() {
        let words = ["one", "three", "eleven"].map(String::from).to_vec();
        assert_eq!(total_len(words), 3 + 5 + 6);
        assert_eq!(total_len(vec![]), 0);
    }
}
