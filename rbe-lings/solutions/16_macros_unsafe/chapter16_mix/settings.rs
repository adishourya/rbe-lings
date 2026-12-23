use std::collections::BTreeMap;

/// Reads lines like "food = 700". Comments and lines that make no sense are left out.
pub fn parse(text: &str) -> BTreeMap<String, i32> {
    text.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('='))
        .filter_map(|(key, value)| Some((key.trim().to_string(), value.trim().parse().ok()?)))
        .collect()
}
