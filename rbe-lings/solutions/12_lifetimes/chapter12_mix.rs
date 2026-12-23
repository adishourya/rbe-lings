struct Stats<'a> {
    longest: &'a str,
    first_line: &'a str,
    words: usize,
}

fn stats(text: &str) -> Option<Stats<'_>> {
    let mut longest = text.split_whitespace().next()?;
    let mut words = 0;
    for word in text.split_whitespace() {
        words += 1;
        if word.len() > longest.len() {
            longest = word;
        }
    }
    let first_line = text.lines().next()?;
    Some(Stats {
        longest,
        first_line,
        words,
    })
}

fn longest_of<'a>(a: &Stats<'a>, b: &Stats<'a>) -> &'a str {
    if b.longest.len() > a.longest.len() {
        b.longest
    } else {
        a.longest
    }
}

fn summary(stats: &Stats) -> String {
    format!("{} words, longest: {}", stats.words, stats.longest)
}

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
