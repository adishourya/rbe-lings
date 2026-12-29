use std::collections::HashMap;

fn prices() -> HashMap<&'static str, u32> {
    HashMap::from([("tea", 3), ("cake", 5), ("toast", 2)])
}

fn describe(menu: &HashMap<&str, u32>, item: &str) -> String {
    match menu.get(item) {
        Some(p) => format!("{item}: {p}"),
        None => format!("no {item}"),
    }
}

fn price_or_zero(menu: &HashMap<&str, u32>, item: &str) -> u32 {
    menu.get(item).copied().unwrap_or(0)
}

fn bill(menu: &HashMap<&str, u32>, order: &[&str]) -> u32 {
    let mut total = 0;
    for item in order {
        if let Some(p) = menu.get(item) {
            total += p;
        }
    }
    total
}

fn combo(menu: &HashMap<&str, u32>, a: &str, b: &str) -> Option<u32> {
    let pa = menu.get(a)?;
    let pb = menu.get(b)?;
    Some(pa + pb)
}

fn main() {
    let menu = prices();
    println!("{} / {}", describe(&menu, "tea"), describe(&menu, "soup"));
    println!("{}", price_or_zero(&menu, "soup"));
    println!("{}", bill(&menu, &["tea", "soup", "cake"]));
    println!(
        "{:?} {:?}",
        combo(&menu, "tea", "cake"),
        combo(&menu, "tea", "soup")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes() {
        let menu = prices();
        assert_eq!(describe(&menu, "tea"), "tea: 3");
        assert_eq!(describe(&menu, "soup"), "no soup");
    }

    #[test]
    fn defaults_to_zero() {
        let menu = prices();
        assert_eq!(price_or_zero(&menu, "cake"), 5);
        assert_eq!(price_or_zero(&menu, "soup"), 0);
    }

    #[test]
    fn bills() {
        let menu = prices();
        assert_eq!(bill(&menu, &["tea", "soup", "cake"]), 8);
        assert_eq!(bill(&menu, &[]), 0);
    }

    #[test]
    fn combos() {
        let menu = prices();
        assert_eq!(combo(&menu, "tea", "cake"), Some(8));
        assert_eq!(combo(&menu, "tea", "soup"), None);
        assert_eq!(combo(&menu, "soup", "tea"), None);
    }
}
