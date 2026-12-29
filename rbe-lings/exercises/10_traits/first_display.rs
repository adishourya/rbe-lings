// GOAL
//   Say how your own types look when they're printed with `{}`.
//
// DO
//   1. Implement `Display` for `Time`: hours and minutes with two digits each, like "09:05".
//   2. Implement `Display` for `Size`: "small" or "large".
//
// RULES
//   - Leave the types, `main` and the tests as they are.
//
// PRINTS, when it's right
//   09:05 small
//
// `rbe` also runs the tests at the bottom of this file.

use std::fmt;

struct Time {
    hours: i32,
    minutes: i32,
}

enum Size {
    Small,
    Large,
}

fn main() {
    println!(
        "{} {}",
        Time {
            hours: 9,
            minutes: 5
        },
        Size::Small
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            Time {
                hours: 9,
                minutes: 5
            }
            .to_string(),
            "09:05"
        );
        assert_eq!(Size::Small.to_string(), "small");
        assert_eq!(
            format!(
                "a {} tea at {}",
                Size::Large,
                Time {
                    hours: 16,
                    minutes: 30
                }
            ),
            "a large tea at 16:30"
        );
    }
}
