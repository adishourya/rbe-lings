// Practises: variadic macros: any number of arguments, handled by recursion.
// RBE: macro_rules! → Variadics

macro_rules! calculate {
    // One `eval`: a vector with the source text and the value.
    (eval $e:expr) => {
        vec![(stringify!($e), $e)]
    };
    // More than one: handle the first, then recurse on the rest and append.
    (eval $e:expr, $(eval $es:expr),+) => {{
        let mut results = calculate!(eval $e);
        results.extend(calculate!($(eval $es),+));
        results
    }};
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
