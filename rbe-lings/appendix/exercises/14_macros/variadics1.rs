// Practises: variadic macros: any number of arguments, handled by recursion.
// RBE: macro_rules! → Variadics

macro_rules! calculate {
    // One `eval`: a vector with the source text and the value.
    (eval $e:expr) => {
        vec![(stringify!($e), $e)]
    };
    // TODO: add a rule for two or more `eval`s separated by commas. Handle the first one with
    // the rule above, call `calculate!` recursively on the rest, and join the two vectors.
}

fn main() {
    for (src, value) in calculate! {
        eval 1 + 2,
        eval (1 + 2) * (5 / 2)
    } {
        println!("{src} = {value}");
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn one() {
        assert_eq!(calculate! { eval 6 * 7 }, [("6 * 7", 42)]);
    }

    #[test]
    fn several() {
        let results = calculate! {
            eval 1 + 2,
            eval 3 * 4,
            eval (1 + 2) * (5 / 2)
        };
        assert_eq!(
            results,
            [("1 + 2", 3), ("3 * 4", 12), ("(1 + 2) * (5 / 2)", 6)]
        );
    }
}
