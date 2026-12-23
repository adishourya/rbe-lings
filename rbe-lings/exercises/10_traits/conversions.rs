use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

// TODO:
// - `From<(u8, u8, u8)>` for Color
// - `FromStr` for Color: "255,128,0". The error is a String: "need three numbers" if there aren't
//   three parts, and "not 0 to 255: x" for a part x that isn't a number that fits.

fn main() {
    let orange: Color = (255, 128, 0).into();
    println!("{orange:?} {:?}", "255,128,0".parse::<Color>());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let orange = Color {
            red: 255,
            green: 128,
            blue: 0,
        };
        assert_eq!(Color::from((255, 128, 0)), orange);
        assert_eq!("255,128,0".parse(), Ok(orange));
        assert_eq!(
            "1,2".parse::<Color>(),
            Err(String::from("need three numbers"))
        );
        assert_eq!(
            "1,2,300".parse::<Color>(),
            Err(String::from("not 0 to 255: 300"))
        );
    }
}
