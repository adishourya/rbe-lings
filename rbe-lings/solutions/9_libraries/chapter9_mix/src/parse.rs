// Reads lines like "Tea,350".

#[derive(Debug, PartialEq)]
pub struct Expense {
    pub name: String,
    pub cents: i32,
}

pub fn parse(text: &str) -> Result<Vec<Expense>, String> {
    let mut all = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_two_lines() {
        let all = parse("Tea,350\nCake,405").unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[1].cents, 405);
    }

    #[test]
    fn empty_lines_are_skipped() {
        assert_eq!(parse("Tea,350\n\nCake,405").unwrap().len(), 2);
    }
}
