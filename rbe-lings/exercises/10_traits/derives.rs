// GOAL
//   Let the compiler write the traits. Which ones does the code below need?
//
// DO
//   1. Above each of the three types, add a `derive` line with the traits it needs. The compiler
//      names the ones that are missing.
//
// RULES
//   - Only add `derive` lines, and change nothing else.
//   - Give `Version` and `Color` no more than they need. (`rbe` doesn't check this one.)
//
// PRINTS, when it's right
//   Version { major: 1, minor: 2 } true
//   Settings { name: "", volume: 0, muted: false }
//
// `rbe` also runs the tests at the bottom of this file.

struct Version {
    major: u32,
    minor: u32,
}

enum Color {
    Red,
    Green,
}

struct Settings {
    name: String,
    volume: i32,
    muted: bool,
}

fn newest(versions: &[Version]) -> Option<Version> {
    let mut sorted = versions.to_vec();
    sorted.sort();
    sorted.pop()
}

fn main() {
    let v = Version { major: 1, minor: 2 };
    let same = v;
    println!("{v:?} {}", v == same);
    println!("{:?}", Settings::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let list = [
            Version { major: 1, minor: 9 },
            Version { major: 2, minor: 0 },
            Version {
                major: 1,
                minor: 10,
            },
        ];
        assert_eq!(newest(&list), Some(Version { major: 2, minor: 0 }));
        let mut votes = std::collections::HashMap::new();
        votes.insert(Color::Red, 2);
        votes.insert(Color::Green, 5);
        assert_eq!(votes.get(&Color::Green), Some(&5));
        let s = Settings::default();
        assert_eq!((s.name.as_str(), s.volume, s.muted), ("", 0, false));
    }
}
