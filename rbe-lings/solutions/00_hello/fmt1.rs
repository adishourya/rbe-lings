use std::fmt;

struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "RGB ({}, {}, {}) 0x{:02X}{:02X}{:02X}",
            self.red, self.green, self.blue, self.red, self.green, self.blue
        )
    }
}

struct City {
    name: &'static str,
    lat: f32,
}

impl fmt::Display for City {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let lat_c = if self.lat >= 0.0 { 'N' } else { 'S' };
        write!(f, "{}: {:.3}°{}", self.name, self.lat.abs(), lat_c)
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
