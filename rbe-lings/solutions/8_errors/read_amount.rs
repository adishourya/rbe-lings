fn cents(text: &str) -> Result<i32, String> {
    let text = text.trim();
    match text.parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("\"{text}\" isn't an amount")),
    }
}

fn add(a: &str, b: &str) -> Result<i32, String> {
    match (cents(a), cents(b)) {
        (Ok(a), Ok(b)) => Ok(a + b),
        (Err(e), _) => Err(e),
        (_, Err(e)) => Err(e),
    }
}

fn to_u8(n: i32) -> Option<u8> {
    let result: Result<u8, _> = n.try_into();
    match result {
        Ok(n) => Some(n),
        Err(_) => None,
    }
}

fn main() {
    println!("{:?} {:?}", cents(" 350 "), cents("abc"));
    println!("{:?} {:?}", add("1", "2"), add("1", "x"));
    println!("{:?} {:?}", to_u8(200), to_u8(300));
}
