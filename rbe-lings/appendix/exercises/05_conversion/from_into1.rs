// Practises: implementing `From`, and getting `Into` for free.
// RBE: Conversion → From and Into

struct Celsius(f64);
struct Fahrenheit(f64);

impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        // TODO: F = C * 9 / 5 + 32
        todo!()
    }
}

#[derive(Debug, PartialEq)]
struct Rgb {
    r: u8,
    g: u8,
    b: u8,
}

// TODO: implement `From<u32> for Rgb`, reading a hex colour like 0x336699 as
// r = 0x33, g = 0x66, b = 0x99. Shift right (`>>`) and mask (`& 0xff`), then cast with `as u8`.

fn boiling() -> Fahrenheit {
    let c = Celsius(100.0);
    // TODO: convert `c` with `.into()` rather than calling `Fahrenheit::from` yourself.
    todo!()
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
