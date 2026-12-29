// Practises: `String` versus `&str`, `push_str`, f-strings as `format!`, and characters versus
// bytes (`chars().count()` versus `len()`).
// Python: `s += "..."`, f"...", `len(s)`.
// Lesson: Start here → Strings and collections. RBE: Std library types → Strings.

fn shout(word: &str) -> String {
    // Python:
    //     out = word.upper()
    //     out += "!!"
    //     return out
    let out = word.to_uppercase();
    // TODO: append "!!" to `out` with `push_str`. (You'll need `mut` too.)
    out
}

fn badge(name: &str, level: u32) -> String {
    // Python: return f"{name} (level {level})"
    // TODO: build it with `format!`. `name + " (level "` doesn't work on a `&str`.
    todo!()
}

fn char_count(s: &str) -> usize {
    // Python: len(s), which counts characters.
    // TODO: `s.len()` counts UTF-8 bytes, so "héllo" gives 6. Count characters instead.
    s.len()
}

fn initials(full_name: &str) -> String {
    // Python: "".join(part[0] for part in full_name.split())
    // `s[0]` doesn't exist in Rust; `part.chars().next()` gives the first char as an Option.
    let mut out = String::new();
    for part in full_name.split_whitespace() {
        if let Some(c) = part.chars().next() {
            // TODO: add `c` to `out`. A `char` is pushed with `push`, a `&str` with `push_str`.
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
