// Practises: implementing `fmt::Display` by hand.
// RBE: Formatted print → Display
//
// `Debug` can be derived, but `Display` is meant for users, so you write it yourself.

use std::fmt;

#[derive(Debug)]
struct Point2D {
    x: f64,
    y: f64,
}

// TODO: implement `fmt::Display` for `Point2D` so it prints as `(x, y)`.
// TODO: implement `fmt::Display` for `Complex` so it prints as `a+bi`, e.g. `3.3+7.2i`.
//       Negative imaginary parts should print as `3.3-7.2i`.

#[derive(Debug)]
struct Complex {
    real: f64,
    imag: f64,
}

fn main() {
    println!("{}", Point2D { x: 3.3, y: 7.2 });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point() {
        assert_eq!(Point2D { x: 3.3, y: 7.2 }.to_string(), "(3.3, 7.2)");
    }

    #[test]
    fn complex() {
        assert_eq!(
            Complex {
                real: 3.3,
                imag: 7.2
            }
            .to_string(),
            "3.3+7.2i"
        );
        assert_eq!(
            Complex {
                real: 3.3,
                imag: -7.2
            }
            .to_string(),
            "3.3-7.2i"
        );
    }
}
