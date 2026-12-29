// Practises: calling macros: the `!`, format strings checked at compile time, `{:?}` and `{:.2}`,
// `vec!` and `assert_eq!`.
// Python: f-strings, `repr()`, list literals, `assert a == b`.
// Lesson: Start here → Macros. RBE: Hello World → Formatted print, Formatting.
//
// This file doesn't compile. Each TODO marks one mistake.

fn greeting(name: &str, age: u32) -> String {
    // Python: f"{name} is {age}"
    // TODO: two `{}` but only one argument.
    format!("{} is {}", name)
}

fn price(p: f64) -> String {
    // Python: f"${p:.2f}"  ->  "$3.50"
    // TODO: show exactly two decimals.
    format!("${}", p)
}

fn show(xs: &[i32]) -> String {
    // Python: repr(xs)  ->  "[1, 2, 3]"
    // TODO: a slice has no `Display` (`{}`), only `Debug`.
    format!("{}", xs)
}

fn squares() -> Vec<i32> {
    // Python: [1, 4, 9]
    // TODO: `vec` is a macro, and it uses square brackets.
    vec(1, 4, 9)
}

fn halve(n: i32) -> i32 {
    // Python: assert n % 2 == 0, f"{n} is odd"
    // TODO: `assert_eq` is a macro too.
    assert_eq(n % 2, 0, "{n} is odd");
    n / 2
}

fn main() {
    // TODO: and so is `println`.
    println("{}", greeting("Ada", 36));
    println!(
        "{} {} {:?} {}",
        price(3.5),
        show(&[1, 2]),
        squares(),
        halve(10)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(greeting("Ada", 36), "Ada is 36");
    }

    #[test]
    fn prices() {
        assert_eq!(price(3.5), "$3.50");
        assert_eq!(price(2.0 / 3.0), "$0.67");
    }

    #[test]
    fn shows() {
        assert_eq!(show(&[1, 2, 3]), "[1, 2, 3]");
    }

    #[test]
    fn builds_squares() {
        assert_eq!(squares(), [1, 4, 9]);
    }

    #[test]
    fn halves() {
        assert_eq!(halve(10), 5);
    }

    #[test]
    #[should_panic(expected = "3 is odd")]
    fn refuses_odd() {
        halve(3);
    }
}
