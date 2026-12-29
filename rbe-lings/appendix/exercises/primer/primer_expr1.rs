// Practises: a block's last expression is its value; `return` is for leaving early.
// Python: `def f(x): return x * 2`, written the Rust way.
// Lesson: Start here → Expressions. RBE: Expressions, Functions.
//
// TODO: these functions don't compile. Each one promises a value but returns `()`.
// Read the compiler's `help:` line, then fix them.

fn double(x: i32) -> i32 {
    x * 2;
}

fn describe(n: i32) -> &'static str {
    // Python: return "even" if n % 2 == 0 else "odd"
    if n % 2 == 0 {
        "even"
    } else {
        "odd"
    };
}

fn hypotenuse(w: f64, h: f64) -> f64 {
    let squares = w * w + h * h;
    squares.sqrt();
}

fn first_negative(xs: &[i32]) -> i32 {
    // Python:
    //     for x in xs:
    //         if x < 0:
    //             return x
    //     return 0
    for &x in xs {
        if x < 0 {
            // TODO: leave the function early with `x`.
        }
    }
    0
}

fn main() {
    println!("{} {} {}", double(4), describe(3), hypotenuse(3.0, 4.0));
    println!("{}", first_negative(&[3, -1, -7]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles() {
        assert_eq!(double(21), 42);
    }

    #[test]
    fn describes() {
        assert_eq!(describe(4), "even");
        assert_eq!(describe(7), "odd");
    }

    #[test]
    fn hypotenuses() {
        assert_eq!(hypotenuse(3.0, 4.0), 5.0);
    }

    #[test]
    fn early_return() {
        assert_eq!(first_negative(&[3, -1, -7]), -1);
        assert_eq!(first_negative(&[1, 2]), 0);
    }
}
