use std::str::FromStr;

pub struct Expense {
    pub category: String,
    pub cents: i32,
}

impl FromStr for Expense {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, String> {
        let parts: Vec<&str> = line.split(',').collect();
        let [_name, category, cents] = parts.as_slice() else {
            return Err(format!("not three parts: {line}"));
        };
        Ok(Expense {
            category: category.to_string(),
            cents: cents.parse().map_err(|e| format!("{cents}: {e}"))?,
        })
    }
}
