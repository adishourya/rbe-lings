// Statistics about a long text, without copying any of it.
//
// TODO:
// - `Stats` holds a loan of the text's longest word and of its first line, and the number of words.
// - `stats(text)`: None if there are no words. On a draw, the first longest word. (Compare
//   `len()`.)
// - `longest_of(a, b)`: takes two `Stats` of texts that may have different owners, and gives back
//   the longer of the two longest words (on a draw, that of `a`).
// - `summary(stats)`: a new String: "7 words, longest: teapots"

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
