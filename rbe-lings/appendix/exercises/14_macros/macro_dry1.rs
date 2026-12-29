// Practises: using macros to avoid repeating near-identical code (impls and tests).
// RBE: macro_rules! → DRY (Don't Repeat Yourself)

trait Describe {
    fn describe(&self) -> String;
}

impl Describe for i32 {
    fn describe(&self) -> String {
        format!("{} {}", "int", self)
    }
}

// TODO: the tests also need `Describe` for `f64` ("float"), `bool` ("bool") and `char` ("char").
// Don't copy the impl above three times: write a macro `impl_describe!` that generates it, and
// use it for all four types (then delete the handwritten impl). For example:
//     impl_describe!(i32 => "int", f64 => "float", bool => "bool", char => "char");

fn main() {
    println!("{}", 7.describe());
    println!("{}", 'x'.describe());
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests can be DRY too: one macro call, many asserts.
    macro_rules! check {
        ($($value:expr => $want:expr),* $(,)?) => {
            $( assert_eq!($value.describe(), $want); )*
        };
    }

    #[test]
    fn describes() {
        check!(
            7 => "int 7",
            -3 => "int -3",
            2.5 => "float 2.5",
            true => "bool true",
            'x' => "char x",
        );
    }
}
