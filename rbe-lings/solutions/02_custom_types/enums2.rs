#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red = 0xff0000,
    Green = 0x00ff00,
    Blue = 0x0000ff,
}

#[derive(Debug, PartialEq)]
enum Stage {
    Beginner,
    Advanced,
}

fn hex(c: Color) -> String {
    format!("#{:06x}", c as i32)
}

fn describe(stage: Stage) -> &'static str {
    use Stage::{Advanced, Beginner};
    match stage {
        Beginner => "beginners are starting their learning journey",
        Advanced => "advanced learners are mastering their subjects",
    }
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors() {
        assert_eq!(hex(Color::Red), "#ff0000");
        assert_eq!(hex(Color::Green), "#00ff00");
        assert_eq!(hex(Color::Blue), "#0000ff");
    }

    #[test]
    fn stages() {
        assert_eq!(
            describe(Stage::Beginner),
            "beginners are starting their learning journey"
        );
        assert_eq!(
            describe(Stage::Advanced),
            "advanced learners are mastering their subjects"
        );
    }
}
