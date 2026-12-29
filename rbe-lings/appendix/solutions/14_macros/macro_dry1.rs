// Practises: using macros to avoid repeating near-identical code (impls and tests).
// RBE: macro_rules! → DRY (Don't Repeat Yourself)

trait Describe {
    fn describe(&self) -> String;
}

// One macro call writes every impl. The `$(...)*` around the whole `impl` repeats it once
// for each `type => label` pair.
macro_rules! impl_describe {
    ($($t:ty => $label:expr),* $(,)?) => {
        $(
            impl Describe for $t {
                fn describe(&self) -> String {
                    format!("{} {}", $label, self)
                }
            }
        )*
    };
}

impl_describe!(i32 => "int", f64 => "float", bool => "bool", char => "char");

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
