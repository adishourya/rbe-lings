// Practises: format specifiers (`{:02X}`, precision `{:.3}`, sign `{:+}`).
// RBE: Formatted print → Formatting

use std::fmt;

struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

// TODO: implement `Display` for `Color` as `RGB (r, g, b) 0xRRGGBB`,
// with the hex part upper-case and zero-padded to two digits per channel.
// Example: Color { red: 0, green: 3, blue: 254 } -> "RGB (0, 3, 254) 0x0003FE"

struct City {
    name: &'static str,
    lat: f32,
}

impl fmt::Display for City {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // TODO: print the name, then the absolute latitude with 3 decimals,
        // then `N` for lat >= 0 and `S` otherwise. Example: "Dublin: 53.348°N"
        todo!()
    }
}

fn main() {
    println!(
        "{}",
        Color {
            red: 128,
            green: 255,
            blue: 90
        }
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color() {
        let c = Color {
            red: 0,
            green: 3,
            blue: 254,
        };
        assert_eq!(c.to_string(), "RGB (0, 3, 254) 0x0003FE");
    }

    #[test]
    fn city() {
        assert_eq!(
            City {
                name: "Dublin",
                lat: 53.3478
            }
            .to_string(),
            "Dublin: 53.348°N"
        );
        assert_eq!(
            City {
                name: "Lima",
                lat: -12.046
            }
            .to_string(),
            "Lima: 12.046°S"
        );
    }
}
