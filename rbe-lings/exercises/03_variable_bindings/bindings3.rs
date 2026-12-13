// Practises: declaring a binding before initialising it; the compiler forbids reading
// uninitialised variables.
// RBE: Variable Bindings → Declare first

fn classify(n: i32) -> &'static str {
    let label: &'static str;
    if n < 0 {
        label = "negative";
    } else if n == 0 {
        label = "zero";
    }
    // TODO: the compiler says `label` might be uninitialised here. Why? Fix it.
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
