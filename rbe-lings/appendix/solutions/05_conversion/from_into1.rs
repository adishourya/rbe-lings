struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

#[derive(Debug, PartialEq)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

impl From<u32> for Rgb {
    fn from(hex: u32) -> Self {
        // The mask keeps just one byte; `as u8` would truncate anyway, but the mask says so.
        Rgb {
            r: ((hex >> 16) & 0xff) as u8,
            g: ((hex >> 8) & 0xff) as u8,
            b: (hex & 0xff) as u8,
        }
    }
}

fn boiling() -> Fahrenheit {
    let c = Celsius(100.0);
    // Implementing `From<Celsius> for Fahrenheit` gave us `Into<Fahrenheit> for Celsius`;
    // the return type tells `into` which conversion to pick.
    c.into()
}

fn main() {
    let teal: Rgb = 0x008080.into();
    println!("{}°F, rgb({}, {}, {})", boiling().0, teal.r, teal.g, teal.b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperatures() {
        assert_eq!(Fahrenheit::from(Celsius(0.0)).0, 32.0);
        assert_eq!(Fahrenheit::from(Celsius(-40.0)).0, -40.0);
        assert_eq!(boiling().0, 212.0);
    }

    #[test]
    fn colours() {
        assert_eq!(
            Rgb::from(0x336699),
            Rgb {
                r: 0x33,
                g: 0x66,
                b: 0x99
            }
        );
        let red: Rgb = 0xff0000.into();
        assert_eq!(red, Rgb { r: 255, g: 0, b: 0 });
    }
}
