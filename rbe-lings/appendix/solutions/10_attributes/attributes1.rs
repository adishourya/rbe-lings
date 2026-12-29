// An inner attribute at the top of the crate root applies to the entire crate: from here on,
// breaking the naming conventions is a compile error, not just a warning.
#![deny(non_snake_case, non_camel_case_types)]

// These two names mirror a C library's API. An outer `allow` exempts exactly one item, so the
// crate-wide rule still catches every other badly named item.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq)]
struct rgb_color {
    r: u8,
    g: u8,
    b: u8,
}

#[allow(non_snake_case)]
fn RGBToHex(c: rgb_color) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}

fn main() {
    let orange = rgb_color {
        r: 255,
        g: 165,
        b: 0,
    };
    println!("{orange:?} is {}", RGBToHex(orange));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex() {
        let c = rgb_color {
            r: 255,
            g: 165,
            b: 0,
        };
        assert_eq!(RGBToHex(c), "#ffa500");
        assert_eq!(RGBToHex(rgb_color { r: 1, g: 2, b: 3 }), "#010203");
    }
}
