fn unstack(mut stack: Vec<char>) -> String {
    let mut out = String::new();
    // `pop` returns `None` once the stack is empty, which ends the loop.
    while let Some(c) = stack.pop() {
        out.push(c);
    }
    out
}

fn follow(links: &[Option<usize>], start: usize) -> Vec<usize> {
    let mut visited = vec![start];
    let mut current = start;
    while let Some(next) = links[current] {
        visited.push(next);
        current = next;
    }
    visited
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
