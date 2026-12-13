use std::collections::HashMap;
use std::fmt::Display;

trait Store {
    // Without the bound, `View<'a>` could be asked for with an `'a` longer than `Self` lives,
    // and then `&'a str` borrowing from `self` would make no sense.
    type View<'a>
    where
        Self: 'a;

    fn get(&self, key: &str) -> Option<Self::View<'_>>;
}

struct Plain(HashMap<String, String>);
struct Upper(HashMap<String, String>);

impl Store for Plain {
    type View<'a>
        = &'a str
    where
        Self: 'a;

    fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }
}

// An owned view ignores the lifetime: `String` lives as long as the caller wants.
impl Store for Upper {
    type View<'a>
        = String
    where
        Self: 'a;

    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).map(|v| v.to_uppercase())
    }
}

// "k1=v1, k2=?" for keys k1 (found) and k2 (missing).
fn render<S>(store: &S, keys: &[&str]) -> String
where
    // Each `get` borrows `store` for a different, unnamed lifetime, so the bound must hold
    // for all of them at once.
    S: Store,
    for<'a> S::View<'a>: Display,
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
