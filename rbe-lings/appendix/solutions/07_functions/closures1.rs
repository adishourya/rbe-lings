fn add_outer(i: i32) -> (i32, i32) {
    let outer_var = 42;

    let closure_annotated = |i: i32| -> i32 { i + outer_var };
    // Parameter and return types are inferred from the call below; a single expression needs
    // no braces.
    let closure_inferred = |i| i + outer_var;

    (closure_annotated(i), closure_inferred(i))
}

fn echo_both() -> (i32, String) {
    // Every closure has exactly one concrete signature, so one per type.
    let echo_number = |x| x;
    let echo_text = |x| x;
    let number = echo_number(5);
    let text = echo_text(String::from("five"));
    (number, text)
}

fn main() {
    let one = || 1;
    println!("{} {:?} {:?}", one(), add_outer(1), echo_both());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds() {
        assert_eq!(add_outer(1), (43, 43));
        assert_eq!(add_outer(-42), (0, 0));
    }

    #[test]
    fn echoes() {
        assert_eq!(echo_both(), (5, "five".to_string()));
    }
}
