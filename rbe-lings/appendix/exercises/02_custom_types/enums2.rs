// Practises: `use` on enum variants, C-like enums with explicit discriminants, casting with `as`.
// RBE: Enums → use, C-like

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
    // A C-like enum can be cast to an integer with `as`. Return e.g. "#ff0000".
    todo!()
}

fn describe(stage: Stage) -> &'static str {
    // Bring the variants into scope so you can write `Beginner` instead of `Stage::Beginner`.
    // TODO: add a `use` line here.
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
