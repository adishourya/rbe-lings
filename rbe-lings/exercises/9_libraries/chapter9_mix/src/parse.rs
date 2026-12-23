// Reads lines like "Tea,350".
//
// TODO: `parse(text)` is finished, but has a mistake. Write a test for a normal text and one for
// an empty line in the middle, which should simply be skipped. Then correct it.

#[derive(Debug, PartialEq)]
pub struct Expense {
    pub name: String,
    pub cents: i32,
}

pub fn parse(text: &str) -> Result<Vec<Expense>, String> {
    let mut all = Vec::new();
    for line in text.lines() {
        let Some((name, amount)) = line.split_once(',') else {
            return Err(format!("no comma: {line}"));
        };
        let Ok(cents) = amount.parse() else {
            return Err(format!("not a number: {amount}"));
        };
        all.push(Expense {
            name: String::from(name),
            cents,
        });
    }
    Ok(all)
}
