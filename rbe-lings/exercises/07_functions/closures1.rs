// Practises: closure syntax (`|args| body`), annotated vs inferred closures, capturing the
// environment, and how a closure's types are fixed by its first use.
// RBE: Functions → Closures

fn add_outer(i: i32) -> (i32, i32) {
    let outer_var = 42;

    // A regular function can't use `outer_var`:
    //     fn function(i: i32) -> i32 { i + outer_var }  // error[E0434]
    // A closure can, because it captures its environment.

    // TODO: make both closures return `i + outer_var`. Keep the first fully annotated; write the
    // second with no annotations at all and no braces.
    let closure_annotated = |i: i32| -> i32 { todo!() };
    let closure_inferred = |i| todo!();

    (closure_annotated(i), closure_inferred(i))
}

fn echo_both() -> (i32, String) {
    // TODO: this doesn't compile. An unannotated closure gets its parameter type from its first
    // call, and the type is then fixed. Use a second closure for the `String`.
    let echo = |x| x;
    let number = echo(5);
    let text = echo(String::from("five"));
    (number, text)
}

fn main() {
    let one = || 1; // no arguments: `||`
    println!("{} {:?} {:?}", one(), add_outer(1), echo_both());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add_outer(1), (43, 43));
        assert_eq!(add_outer(-42), (0, 0));
    }

    #[test]
    fn echoes() {
        assert_eq!(echo_both(), (5, "five".to_string()));
    }
}
