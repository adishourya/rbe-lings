pub enum ParseError {
    NoComma(String),
    NotAnAmount(String),
    BelowZero(i32),
}

fn cents(line: &str) -> Result<i32, ParseError> {
    let Some((_, amount)) = line.split_once(',') else {
        return Err(ParseError::NoComma(String::from(line)));
    };
    match amount.parse() {
        Ok(n) if n < 0 => Err(ParseError::BelowZero(n)),
        Ok(n) => Ok(n),
        Err(_) => Err(ParseError::NotAnAmount(String::from(amount))),
    }
}

pub fn total(text: &str) -> Result<i32, (usize, ParseError)> {
    let mut sum = 0;
    for (i, line) in text.lines().enumerate() {
        sum += numbered(i + 1, cents(line))?;
    }
    Ok(sum)
}

fn numbered(line: usize, result: Result<i32, ParseError>) -> Result<i32, (usize, ParseError)> {
    match result {
        Ok(n) => Ok(n),
        Err(e) => Err((line, e)),
    }
}

pub fn message(error: &ParseError) -> String {
    match error {
        ParseError::NoComma(line) => format!("no comma in \"{line}\""),
        ParseError::NotAnAmount(text) => format!("\"{text}\" isn't an amount"),
        ParseError::BelowZero(n) => format!("{n} is below zero"),
    }
}
