// Practises: outer attributes `#[...]` (apply to the next item) vs inner attributes `#![...]`
// (apply to the enclosing item, here the whole crate), and attributes that take a list.
// RBE: Attributes

// An inner attribute at the top of the crate root applies to the entire crate: from here on,
// breaking the naming conventions is a compile error, not just a warning.
#![deny(non_snake_case, non_camel_case_types)]

// These two names mirror a C library's API, so they must stay exactly as they are.
// TODO: allow the names on just these two items with outer attributes, instead of loosening
// the rule for the whole crate. `allow` takes the lint name in parentheses.
#[derive(Debug, Clone, Copy, PartialEq)] // one attribute, a list of values
struct rgb_color {
    r: u8,
    g: u8,
    b: u8,
}

fn RGBToHex(c: rgb_color) -> String {
    // TODO: "#rrggbb" in lower-case hex, two digits per channel: `{:02x}`.
    todo!()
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
