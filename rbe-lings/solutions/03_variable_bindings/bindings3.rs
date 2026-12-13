fn classify(n: i32) -> &'static str {
    let label: &'static str;
    if n < 0 {
        label = "negative";
    } else if n == 0 {
        label = "zero";
    } else {
        // Every path must assign `label` before it is read.
        label = "positive";
    }
    label
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes() {
        assert_eq!(classify(-3), "negative");
        assert_eq!(classify(0), "zero");
        assert_eq!(classify(7), "positive");
    }
}
