// GOAL
//   Practise declaring a GAT (`type View<'a> where Self: 'a`), implementing it with a borrowed and
//   an owned type, and bounding it in generic code with `for<'a>`.
//
//   A `Store` looks a key up and returns a *view* of the value. `Plain` hands out a `&str` that
//   borrows from the store (no copy); `Upper` must build a new `String`. With a GAT each
//   implementor picks its own view type, borrowed or not.
//
// DO
//   1. The trait doesn't compile: "missing required bound on `View`". Add it.
//   2. Implement `Store` for `Upper`: its view is an owned, upper-cased `String`.
//   3. `render` must work for any store whose views can be displayed, for every lifetime. Add the
//      bound in its `where` clause (it's a higher-ranked bound: `for<'a> ...`).
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   name=ferris, age=?
//   name=FERRIS, kind=CRAB
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;
use std::fmt::Display;

trait Store {
    type View<'a>;

    fn get(&self, key: &str) -> Option<Self::View<'_>>;
}

struct Plain(HashMap<String, String>);
struct Upper(HashMap<String, String>);

impl Store for Plain {
    type View<'a> = &'a str;

    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}

// "k1=v1, k2=?" for keys k1 (found) and k2 (missing).
fn render<S>(store: &S, keys: &[&str]) -> String
where
    S: Store,
{
    keys.iter()
        .map(|k| match store.get(k) {
            Some(v) => format!("{k}={v}"),
            None => format!("{k}=?"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn table() -> HashMap<String, String> {
    [("name", "ferris"), ("kind", "crab")]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn main() {
    println!("{}", render(&Plain(table()), &["name", "age"]));
    println!("{}", render(&Upper(table()), &["name", "kind"]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_borrows() {
        let store = Plain(table());
        let v: &str = store.get("name").unwrap();
        // Same bytes as the stored string: no copy was made.
        assert!(std::ptr::eq(v, store.0["name"].as_str()));
        assert_eq!(render(&store, &["kind", "x"]), "kind=crab, x=?");
    }

    #[test]
    fn upper_owns() {
        let store = Upper(table());
        let v: String = store.get("kind").unwrap();
        assert_eq!(v, "CRAB");
        assert_eq!(render(&store, &["name", "kind"]), "name=FERRIS, kind=CRAB");
        assert_eq!(render(&store, &[]), "");
    }
}
