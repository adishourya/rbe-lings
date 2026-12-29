// Practises: a macro with several rules (arms), matched like a `match`, with literal tokens.
// RBE: macro_rules! → Syntax → Overload

use std::f64::consts::PI;

macro_rules! area {
    // `square` is not a variable: it is a token the caller must type literally.
    (square $s:expr) => {
        $s * $s
    };
    // TODO: add two more rules:
    //   area!(rect W, H)  -> W * H
    //   area!(circle R)   -> PI * R * R
}

fn main() {
    println!("{}", area!(square 3.0));
    println!("{}", area!(rect 2.0, 5.0));
    println!("{:.3}", area!(circle 1.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(area!(square 3.0), 9.0);
        assert_eq!(area!(square 1.0 + 2.0), 9.0);
    }

    #[test]
    fn rects() {
        assert_eq!(area!(rect 2.0, 5.0), 10.0);
        assert_eq!(area!(rect 1.0 + 1.0, 3.0), 6.0);
    }

    #[test]
    fn circles() {
        assert_eq!(area!(circle 1.0), PI);
        assert_eq!(area!(circle 2.0), 4.0 * PI);
    }
}
