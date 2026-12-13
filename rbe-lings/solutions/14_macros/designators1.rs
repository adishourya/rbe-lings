// Practises: macro arguments and their designators (`ident`, `ty`, `expr`), and `stringify!`.
// RBE: macro_rules! → Syntax → Designators

// `ident` matches a name, `ty` a type and `expr` an expression. Only an `ident` can be used
// where Rust expects a name, like after `fn`.
macro_rules! make_getter {
    ($name:ident, $ty:ty, $val:expr) => {
        fn $name() -> $ty {
            $val
        }
    };
}

make_getter!(answer, u32, 40 + 2);
make_getter!(motto, &'static str, "hi");

// `stringify!` turns the tokens of the expression into a string, without evaluating it.
macro_rules! show {
    ($e:expr) => {
        format!("{} = {:?}", stringify!($e), $e)
    };
}

fn main() {
    println!("{}", show!(answer() * 2));
    println!("{}", show!(motto()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getters() {
        assert_eq!(answer(), 42);
        assert_eq!(motto(), "hi");
    }

    #[test]
    fn shows() {
        assert_eq!(show!(1 + 2), "1 + 2 = 3");
        assert_eq!(show!(answer() * 2), "answer() * 2 = 84");
        assert_eq!(show!(motto()), "motto() = \"hi\"");
    }
}
