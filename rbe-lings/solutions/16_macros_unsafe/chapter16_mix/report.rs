use crate::expense::Expense;
use std::collections::BTreeMap;
use std::fmt;

pub struct Report<'a> {
    totals: BTreeMap<&'a str, i32>,
    over: Vec<&'a str>,
    skipped: usize,
}

impl<'a> Report<'a> {
    pub fn new(expenses: &'a [Expense], budgets: &BTreeMap<String, i32>, skipped: usize) -> Self {
        let mut totals = BTreeMap::new();
        for e in expenses {
            *totals.entry(e.category.as_str()).or_insert(0) += e.cents;
        }
        let is_over = |name: &str, cents: i32| budgets.get(name).is_some_and(|b| cents > *b);
        let over = totals
            .iter()
            .filter(|(name, cents)| is_over(name, **cents))
            .map(|(name, _)| *name)
            .collect();
        Report {
            totals,
            over,
            skipped,
        }
    }
}

fn line(f: &mut fmt::Formatter, name: &str, cents: i32) -> fmt::Result {
    let amount = format!("{}.{:02}", cents / 100, cents % 100);
    writeln!(f, "{name:<8}{amount:>6}")
}

impl fmt::Display for Report<'_> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (name, cents) in &self.totals {
            line(f, name, *cents)?;
        }
        line(f, "total", self.totals.values().sum())?;
        if self.skipped > 0 {
            let s = if self.skipped == 1 { "" } else { "s" };
            writeln!(f, "skipped {} line{s}", self.skipped)?;
        }
        if !self.over.is_empty() {
            writeln!(f, "over budget: {}", self.over.join(", "))?;
        }
        Ok(())
    }
}
