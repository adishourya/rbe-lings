// Practises: `while let`: keep looping as long as a pattern matches.
// RBE: Flow of Control → while let

// Pops from the stack until it is empty and returns the popped values in order.
fn unstack(mut stack: Vec<char>) -> String {
    let mut out = String::new();
    // TODO: `while let Some(c) = stack.pop() { ... }`, pushing each `c` onto `out`.
    out
}

// Follows a chain of "next" links, starting at `start`, until a link is `None`.
// `links[i]` is where node i points to. Returns the nodes visited, in order.
fn follow(links: &[Option<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![start];
    let mut current = start;
    // TODO: `while let Some(next) = links[current] { ... }`: record `next` and move to it.
    todo!()
}

fn main() {
    println!(
        "{} {:?}",
        unstack(vec!['a', 'b', 'c']),
        follow(&[Some(2), None, Some(1)], 0)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversed() {
        assert_eq!(unstack(vec!['r', 'u', 's', 't']), "tsur");
        assert_eq!(unstack(vec![]), "");
    }

    #[test]
    fn chains() {
        let links = [Some(3), None, Some(1), Some(2)];
        assert_eq!(follow(&links, 0), vec![0, 3, 2, 1]);
        assert_eq!(follow(&links, 1), vec![1]);
    }
}
