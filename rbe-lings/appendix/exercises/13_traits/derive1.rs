// Practises: `#[derive]` for `Debug`, `Clone`, `Copy`, `PartialEq`, `PartialOrd` and `Default`.
// RBE: Traits → Derive
//
// TODO: this doesn't compile because the types are missing some traits. Read the errors and add
// `#[derive(...)]` lines (only derives: don't change any other code).

struct Centimeters(f64);

struct Inches(i32);

impl Inches {
    fn to_centimeters(self) -> Centimeters {
        Centimeters(f64::from(self.0) * 2.54)
    }
}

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
    println!("{foot:?} is taller than {meter:?}: {}", is_taller(foot, meter));
    println!("{:?}", Settings::default());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compare_lengths() {
        let foot = Inches(12);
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
