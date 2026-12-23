use std::fmt;

struct Time {
    hours: i32,
    minutes: i32,
}

enum Size {
    Small,
    Large,
}

// TODO: implement Display for both.
// - Time looks like "09:05"
// - Size looks like "small" or "large"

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
