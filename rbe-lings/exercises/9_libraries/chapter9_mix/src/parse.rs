// Reads lines like "Tea,350".
//
// Steps 3 and 4 in src/main.rs: `parse(text)` is finished, but has a mistake. Write the two tests at
// the bottom, and then correct it.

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
