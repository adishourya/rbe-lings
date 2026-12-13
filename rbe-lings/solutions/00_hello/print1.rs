fn positional(a: &str, b: &str) -> String {
    format!("{1} loves {0}, and {0} loves {1}", a, b)
}

fn named(subject: &str) -> String {
    format!("the {adj} {subject}", adj = "quick brown")
}

fn padded(n: u32) -> String {
    format!("{n:0>5}")
}

fn captured(width: usize) -> String {
    let word = "hi";
    format!("{word:>width$}")
}

fn main() {
    println!("{}", positional("Alice", "Bob"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positional_args() {
        assert_eq!(
            positional("Alice", "Bob"),
            "Bob loves Alice, and Alice loves Bob"
        );
    }

    #[test]
    fn named_args() {
        assert_eq!(named("fox"), "the quick brown fox");
    }

    #[test]
    fn zero_padding() {
        assert_eq!(padded(42), "00042");
        assert_eq!(padded(123456), "123456");
    }

    #[test]
    fn captured_width() {
        assert_eq!(captured(5), "   hi");
    }
}
