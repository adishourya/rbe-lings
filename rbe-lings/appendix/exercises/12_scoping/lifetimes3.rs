// Practises: lifetimes in function signatures: a returned reference must come from an input with a
// matching lifetime, and a function can never return a reference to its own local data.
// RBE: Scoping rules → Lifetimes → Functions

// TODO (1): "missing lifetime specifier". The result is either `x` or `y`, so the compiler needs
// to be told how the output's lifetime relates to both. Add one lifetime parameter.
fn longest(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

// TODO (2): "cannot return reference to local variable `s`". `s` is dropped when the function
// returns, so no lifetime annotation can save this. Return the `String` itself instead: change
// the return type and the last line.
fn greeting(name: &str) -> &str {
    let mut s = String::from("hello, ");
    s.push_str(name);
    &s
}

// TODO (3): append the larger number to `out`. The function borrows `out` mutably and returns
// nothing, so it needs no lifetimes at all.
fn push_larger(out: &mut Vec<i32>, a: &i32, b: &i32) {
    todo!()
}

fn main() {
    let outer = String::from("a long string");
    let result;
    {
        let inner = String::from("short");
        result = longest(&outer, &inner);
        println!("longest: {result}");
    }
    println!("{}", greeting("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_of_two() {
        assert_eq!(longest("hello", "hi"), "hello");
        assert_eq!(longest("a", "bc"), "bc");
    }

    #[test]
    fn owned_result() {
        assert_eq!(greeting("Ferris"), "hello, Ferris");
    }

    #[test]
    fn larger() {
        let mut out = Vec::new();
        push_larger(&mut out, &3, &9);
        push_larger(&mut out, &-1, &-5);
        assert_eq!(out, [9, -1]);
    }
}
