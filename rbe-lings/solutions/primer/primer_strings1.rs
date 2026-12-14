fn shout(word: &str) -> String {
    let mut out = word.to_uppercase();
    out.push_str("!!");
    out
}

fn badge(name: &str, level: u32) -> String {
    format!("{name} (level {level})")
}

fn char_count(s: &str) -> usize {
    s.chars().count()
}

fn initials(full_name: &str) -> String {
    let mut out = String::new();
    for part in full_name.split_whitespace() {
        if let Some(c) = part.chars().next() {
            out.push(c);
        }
    }
    out
}

fn main() {
    println!("{}", shout("hey"));
    println!("{}", badge("Ada", 3));
    println!("{} {}", char_count("héllo"), "héllo".len());
    println!("{}", initials("Grace Brewster Hopper"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shouts() {
        assert_eq!(shout("hey"), "HEY!!");
    }

    #[test]
    fn badges() {
        assert_eq!(badge("Ada", 3), "Ada (level 3)");
    }

    #[test]
    fn counts_chars() {
        assert_eq!(char_count("héllo"), 5);
        assert_eq!(char_count("日本"), 2);
        assert_eq!(char_count(""), 0);
    }

    #[test]
    fn makes_initials() {
        assert_eq!(initials("Grace Brewster Hopper"), "GBH");
        assert_eq!(initials("Émile Zola"), "ÉZ");
    }
}
