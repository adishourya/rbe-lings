const NTHREADS: u32 = 10;

fn spawn_squares(n: u32) -> Vec<u32> {
    let mut children = vec![];
    for i in 0..n {
        // `move` copies `i` into the closure, so the thread owns everything it touches.
        children.push(std::thread::spawn(move || i * i));
    }
    // `join` blocks until that thread ends and hands back its return value.
    children.into_iter().map(|c| c.join().unwrap()).collect()
}

fn total_len(words: Vec<String>) -> usize {
    // Spawn them all first, then join: joining inside the first loop would run them one by one.
    let handles: Vec<_> = words
        .into_iter()
        .map(|word| std::thread::spawn(move || word.len()))
        .collect();
    handles.into_iter().map(|h| h.join().unwrap()).sum()
}

fn main() {
    println!("{:?}", spawn_squares(NTHREADS));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(
            spawn_squares(NTHREADS),
            [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]
        );
    }

    #[test]
    fn lengths() {
        let words = ["one", "three", "eleven"].map(String::from).to_vec();
        assert_eq!(total_len(words), 3 + 5 + 6);
        assert_eq!(total_len(vec![]), 0);
    }
}
