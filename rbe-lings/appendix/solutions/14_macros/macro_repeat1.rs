// Practises: repetition in macros: `$(...),+` and `$(...),*`, and recursive macros.
// RBE: macro_rules! → Syntax → Repeat

macro_rules! max {
    // Base case: one expression.
    ($x:expr) => {
        $x
    };
    // `$(...),+` matches one or more comma-separated expressions. Recurse on the rest.
    ($x:expr, $($rest:expr),+) => {{
        let a = $x;
        let b = max!($($rest),+);
        if a > b { a } else { b }
    }};
}

macro_rules! sum {
    // `*` allows zero repetitions, so `sum!()` matches too. `$(,)?` allows a trailing comma.
    ($($x:expr),* $(,)?) => {
        0 $(+ $x)*
    };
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
