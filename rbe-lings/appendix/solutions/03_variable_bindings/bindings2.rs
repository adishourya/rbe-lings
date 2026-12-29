fn trace() -> (i32, i32, &'static str) {
    let shadowed = 1;
    let inner;
    {
        let shadowed = shadowed * 10;
        inner = shadowed;
    }
    let shadowed = shadowed + 1;
    let kind = "number";
    let kind = kind.len();
    let _ = kind;
    (shadowed, inner, "done")
}

fn parse_twice(input: &str) -> u32 {
    let input = input.trim();
    let input: u32 = input.parse().unwrap();
    input * 2
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_values() {
        // The inner `shadowed` (10) only lives inside the block; outside, `shadowed` is 1 again.
        let (shadowed, inner, _) = trace();
        assert_eq!(shadowed, 2);
        assert_eq!(inner, 10);
    }

    #[test]
    fn parse() {
        assert_eq!(parse_twice("  21\n"), 42);
    }
}
