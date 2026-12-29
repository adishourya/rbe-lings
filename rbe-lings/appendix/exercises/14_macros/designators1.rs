// Practises: macro arguments and their designators (`ident`, `ty`, `expr`), and `stringify!`.
// RBE: macro_rules! → Syntax → Designators

// TODO: one of these three designators is wrong, so `fn $name()` doesn't compile. Fix it.
macro_rules! make_getter {
    ($name:expr, $ty:ty, $val:expr) => {
        fn $name() -> $ty {
            $val
        }
    };
}

make_getter!(answer, u32, 40 + 2);
make_getter!(motto, &'static str, "hi");

macro_rules! show {
    ($e:expr) => {
        // TODO: expand to a `String` like "1 + 2 = 3": the source text of the expression
        // (`stringify!`), " = ", then its value printed with `{:?}`.
        String::new()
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
