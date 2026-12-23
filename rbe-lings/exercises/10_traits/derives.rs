// TODO: only add `derive` lines, nothing else. Which traits does the code below need? Give
// `Version` and `Color` all they need, and no more than that.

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
