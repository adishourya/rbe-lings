use std::str::FromStr;

#[derive(Debug, PartialEq)]
struct Color {
    red: u8,
    green: u8,
    blue: u8,
}

impl From<(u8, u8, u8)> for Color {
    fn from((red, green, blue): (u8, u8, u8)) -> Self {
        Color { red, green, blue }
    }
}

fn part(text: &str) -> Result<u8, String> {
    match text.trim().parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("not 0 to 255: {text}")),
    }
}

impl FromStr for Color {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, String> {
        let mut parts = Vec::new();
        for p in text.split(',') {
            parts.push(p);
        }
        if parts.len() != 3 {
            return Err(String::from("need three numbers"));
        }
        Ok(Color {
            red: part(parts[0])?,
            green: part(parts[1])?,
            blue: part(parts[2])?,
        })
    }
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
