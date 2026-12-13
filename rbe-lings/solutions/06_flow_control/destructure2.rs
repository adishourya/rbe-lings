fn describe(xs: &[i32]) -> String {
    match xs {
        [] => "empty".to_string(),
        [only] => format!("just {only}"),
        [first, second] => format!("{first} and {second}"),
        // `..` matches the middle, however long it is, so this covers every length >= 3.
        [first, .., last] => format!("{first} to {last}"),
    }
}

fn sum(xs: &[i32]) -> i32 {
    match xs {
        [] => 0,
        // `rest @ ..` binds the remaining elements as a sub-slice.
        [head, rest @ ..] => head + sum(rest),
    }
}

fn rotate_ends(arr: [char; 3]) -> [char; 3] {
    // An array's length is part of its type, so this pattern can't fail: no `match` needed.
    let [a, b, c] = arr;
    [c, b, a]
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
