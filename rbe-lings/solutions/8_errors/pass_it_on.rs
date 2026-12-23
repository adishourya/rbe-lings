#[derive(Debug, PartialEq)]
struct Expense {
    name: String,
    cents: i32,
}

fn number(text: &str) -> Result<i32, String> {
    match text.trim().parse() {
        Ok(n) => Ok(n),
        Err(_) => Err(format!("not a number: {text}")),
    }
}

fn halves(line: &str) -> Result<(&str, &str), String> {
    match line.split_once(',') {
        Some(both) => Ok(both),
        None => Err(format!("no comma: {line}")),
    }
}

fn parse_line(line: &str) -> Result<Expense, String> {
    let (name, cents) = halves(line)?;
    Ok(Expense {
        name: String::from(name),
        cents: number(cents)?,
    })
}

fn parse_all(text: &str) -> Result<Vec<Expense>, String> {
    let mut all = Vec::new();
    for line in text.lines() {
        all.push(parse_line(line)?);
    }
    Ok(all)
}

fn main() {
    println!("{:?}", parse_line("Tea,350"));
    println!("{:?}", parse_all("Tea,350\nCake 405"));
}
