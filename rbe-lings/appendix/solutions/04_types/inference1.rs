fn bytes_of(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for b in text.bytes() {
        bytes.push(b);
    }
    bytes
}

fn double(input: &str) -> i64 {
    // One annotation picks which `FromStr` impl `parse` uses; `n * 2` then follows.
    let n: i64 = input.trim().parse().unwrap();
    n * 2
}

fn count_words(text: &str) -> usize {
    // The `push` below is what tells the compiler this is a `Vec<&str>`.
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        words.push(word);
    }
    words.len()
}

fn main() {
    println!(
        "{:?} {} {}",
        bytes_of("hi"),
        double("21"),
        count_words("a b c")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inferred() {
        assert_eq!(bytes_of("AB"), vec![65, 66]);
        assert_eq!(double(" 21 "), 42);
        assert_eq!(count_words("the quick  brown fox"), 4);
        assert_eq!(count_words(""), 0);
    }
}
