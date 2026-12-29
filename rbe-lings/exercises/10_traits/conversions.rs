// GOAL
//   Turn a tuple and a text into your own type.
//
// DO
//   1. Implement `From<(u8, u8, u8)>` for `Color`: red, green and blue, in this order.
//   2. Implement `FromStr` for `Color`, with String as the error type. It reads texts like
//      "255,128,0".
//   3. If there aren't exactly three parts, the error is "need three numbers".
//   4. If a part isn't a number from 0 to 255, the error is "not 0 to 255: " and that part, like
//      "not 0 to 255: 300".
//
// RULES
//   - Leave the struct, `main` and the tests as they are.
//
// PRINTS, when it's right
//   Color { red: 255, green: 128, blue: 0 } Ok(Color { red: 255, green: 128, blue: 0 })
//
// `rbe` also runs the tests at the bottom of this file.

use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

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
