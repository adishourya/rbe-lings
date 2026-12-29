// Practises: destructuring arrays and slices: fixed-length patterns, `..`, and binding the
// rest with `rest @ ..`.
// RBE: match → Destructuring → arrays/slices

fn describe(xs: &[i32]) -> String {
    // TODO: this doesn't compile: one slice length isn't covered. Add the missing arm,
    // returning "empty".
    match xs {
        [only] => format!("just {only}"),
        [first, second] => format!("{first} and {second}"),
        [first, .., last] => format!("{first} to {last}"),
    }
}

// Adds up a slice by recursion: the head, plus the sum of the rest.
fn sum(xs: &[i32]) -> i32 {
    // TODO: match on `xs`: an empty slice sums to 0; `[head, rest @ ..]` sums to
    // `head + sum(rest)`.
    todo!()
}

// Swaps the first and last elements of a 3-element array.
fn rotate_ends(arr: [char; 3]) -> [char; 3] {
    // TODO: destructure the array with `let [a, b, c] = arr;` and rebuild it.
    todo!()
}

fn main() {
    println!(
        "{} {} {:?}",
        describe(&[1, 2, 3]),
        sum(&[1, 2, 3]),
        rotate_ends(['a', 'b', 'c'])
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descriptions() {
        assert_eq!(describe(&[]), "empty");
        assert_eq!(describe(&[4]), "just 4");
        assert_eq!(describe(&[4, 5]), "4 and 5");
        assert_eq!(describe(&[4, 5, 6, 7]), "4 to 7");
    }

    #[test]
    fn sums() {
        assert_eq!(sum(&[]), 0);
        assert_eq!(sum(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn rotation() {
        assert_eq!(rotate_ends(['x', 'y', 'z']), ['z', 'y', 'x']);
    }
}
