// Practises: `Option` from `HashMap::get`, handled with `match`, `if let`, `unwrap_or` and `?`.
// Python: `d.get(k)` returning None, `d.get(k, default)`, and letting None flow out.
// Lesson: Start here → `Option`, `Result` and `?`. RBE: Error handling → `Option` & `unwrap`.

use std::collections::HashMap;

fn prices() -> HashMap<&'static str, u32> {
    HashMap::from([("tea", 3), ("cake", 5), ("toast", 2)])
}

fn describe(menu: &HashMap<&str, u32>, item: &str) -> String {
    // Python:
    //     p = menu.get(item)
    //     return f"{item}: {p}" if p is not None else f"no {item}"
    // TODO: `match` on `menu.get(item)`, with a `Some(p)` arm and a `None` arm.
    todo!()
}

fn price_or_zero(menu: &HashMap<&str, u32>, item: &str) -> u32 {
    // Python: return menu.get(item, 0)
    // TODO: `get` gives an `Option<&u32>`. `.copied()` turns it into `Option<u32>`; then
    // use `unwrap_or`.
    todo!()
}

fn bill(menu: &HashMap<&str, u32>, order: &[&str]) -> u32 {
    // Python:
    //     total = 0
    //     for item in order:
    //         p = menu.get(item)
    //         if p is not None:   # unknown items are skipped
    //             total += p
    //     return total
    let mut total = 0;
    for item in order {
        // TODO: `if let Some(p) = menu.get(item) { ... }` runs only for known items.
    }
    total
}

fn combo(menu: &HashMap<&str, u32>, a: &str, b: &str) -> Option<u32> {
    // Python: return None if either item is missing, else the sum.
    // TODO: `menu.get(a)?` returns `None` from `combo` right away if `a` is missing.
    let pa = menu.get(a);
    let pb = menu.get(b);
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
