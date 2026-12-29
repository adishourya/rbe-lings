// Practises: `#[derive]` for `Debug`, `Clone`, `Copy`, `PartialEq`, `PartialOrd` and `Default`.
// RBE: Traits → Derive

// `PartialOrd` compares tuple structs field by field, so `Centimeters(1.0) < Centimeters(2.0)`.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Centimeters(f64);

// `Copy` needs `Clone` too: a copy is just a clone that is a plain bit-for-bit copy.
#[derive(Debug, Clone, Copy)]
struct Inches(i32);

impl Inches {
    fn to_centimeters(self) -> Centimeters {
        Centimeters(f64::from(self.0) * 2.54)
    }
}

// `Default` fills every field with its own default: 0, false, an empty `String`.
#[derive(Debug, Default, PartialEq)]
struct Settings {
    volume: u8,
    muted: bool,
    name: String,
}

fn is_taller(a: Inches, b: Centimeters) -> bool {
    a.to_centimeters() > b
}

fn main() {
    let foot = Inches(12);
    let meter = Centimeters(100.0);
    println!(
        "{foot:?} is taller than {meter:?}: {}",
        is_taller(foot, meter)
    );
    println!("{:?}", Settings::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_lengths() {
        let foot = Inches(12);
        // `foot` is used twice: only possible because `Inches` is `Copy`.
        assert!(!is_taller(foot, Centimeters(100.0)));
        assert!(is_taller(foot, Centimeters(30.0)));
        assert_eq!(Inches(1).to_centimeters(), Centimeters(2.54));
        assert!(Centimeters(1.0) < Centimeters(2.0));
    }

    #[test]
    fn default_settings() {
        let s = Settings::default();
        assert_eq!(
            s,
            Settings {
                volume: 0,
                muted: false,
                name: String::new()
            }
        );
    }
}
