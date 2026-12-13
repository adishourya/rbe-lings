// Practises: block scope and shadowing (a new binding with the same name, maybe a new type).
// RBE: Variable Bindings → Scope and Shadowing
//
// Don't change the tests. Fill in the expected values in `trace` without running the code first.
// Then run it and see whether you were right.

fn trace() -> (i32, i32, &'static str) {
    let shadowed = 1;
    let inner;
    {
        let shadowed = shadowed * 10;
        inner = shadowed;
    }
    let shadowed = shadowed + 1;
    let kind = "number";
    let kind = kind.len(); // shadowing can change the type!
    let _ = kind;
    (shadowed, inner, "done")
}

fn parse_twice(input: &str) -> u32 {
    // TODO: use shadowing: `let input = input.trim();` then
    // `let input: u32 = input.parse().unwrap();` and return input * 2.
    todo!()
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trace_values() {
        // TODO: replace the two 0s with the values you expect.
        let (shadowed, inner, _) = trace();
        assert_eq!(shadowed, 0);
        assert_eq!(inner, 0);
    }

    #[test]
    fn parse() {
        assert_eq!(parse_twice("  21\n"), 42);
    }
}
