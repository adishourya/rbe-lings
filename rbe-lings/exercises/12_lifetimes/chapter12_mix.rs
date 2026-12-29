// GOAL
//   Collect statistics about a text without copying any of it.
//
// DO
//   1. Make a struct `Stats` with the fields `longest` (the longest word) and `first_line`, both
//      `&str` and parts of the text, and `words` (how many words there are).
//   2. Write `stats(text)`: it gives back an `Option` with the `Stats`, or None if there are no
//      words. Words are what's between spaces and line breaks. If several are equally long
//      (`len()`), the first one counts.
//   3. Write `longest_of(a, b)`: it takes two references to `Stats`, and gives back the longer of
//      the two longest words, or that of `a` if they're equally long. The result must be allowed
//      to live longer than the two `Stats`.
//   4. Write `summary(stats)`: it takes a reference to `Stats` and gives back a new String like "6
//      words, longest: teapots".
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   6 words, longest: teapots | we sell tea
//
// `rbe` also runs the tests at the bottom of this file.

fn main() {
    let text = "we sell tea\nand also teapots";
    if let Some(s) = stats(text) {
        println!("{} | {}", summary(&s), s.first_line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let one = String::from("we sell tea\nand also teapots");
        let two = String::from("a biscuit-tin");
        let word = {
            let (a, b) = (stats(&one).unwrap(), stats(&two).unwrap());
            assert_eq!(
                (a.longest, a.first_line, a.words),
                ("teapots", "we sell tea", 6)
            );
            assert_eq!(summary(&a), "6 words, longest: teapots");
            longest_of(&a, &b) // the Stats end here, the texts don't
        };
        assert_eq!(word, "biscuit-tin");
        assert!(stats("  ").is_none());
    }
}
