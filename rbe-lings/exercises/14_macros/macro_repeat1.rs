// Practises: repetition in macros: `$(...),+` and `$(...),*`, and recursive macros.
// RBE: macro_rules! → Syntax → Repeat

macro_rules! max {
    // Base case: one expression.
    ($x:expr) => {
        $x
    };
    // `$(...),+` matches one or more comma-separated expressions.
    ($x:expr, $($rest:expr),+) => {{
        // TODO: evaluate `$x`, call `max!` recursively on the rest, and return the larger one.
        todo!()
    }};
}

macro_rules! sum {
    () => {
        0
    };
    // TODO: replace the rule above with one that accepts zero or more comma-separated
    // expressions, plus an optional trailing comma, and adds them up.
}

fn main() {
    println!("{}", max!(3, 9, 4));
    println!("{}", sum!(1, 2, 3));
}

#[cfg(test)]
mod tests {
    #[test]
    fn maxes() {
        assert_eq!(max!(1), 1);
        assert_eq!(max!(3, 9, 4), 9);
        assert_eq!(max!(5, 2 * 3, 1 + 1), 6);
        assert_eq!(max!(-1, -7), -1);
    }

    #[test]
    fn sums() {
        assert_eq!(sum!(), 0);
        assert_eq!(sum!(4), 4);
        assert_eq!(sum!(1, 2, 3), 6);
        assert_eq!(sum!(10, 20,), 30);
    }
}
