// Practises: defaults for `Option`: `or` (eager), `or_else` (lazy), `get_or_insert(_with)`.
// RBE: Error handling → Option & unwrap → Defaults

#[derive(Debug, Clone, Copy, PartialEq)]
enum Fruit {
    Apple,
    Orange,
    Kiwi,
    Lemon,
}

fn first_available(a: Option<Fruit>, b: Option<Fruit>, c: Option<Fruit>) -> Option<Fruit> {
    // `or` keeps the first `Some`; later ones are ignored (but were already evaluated).
    a.or(b).or(c)
}

fn pick(primary: Option<Fruit>, fallback_calls: &mut u32) -> Option<Fruit> {
    // The closure only runs when `primary` is `None`.
    primary.or_else(|| {
        *fallback_calls += 1;
        Some(Fruit::Kiwi)
    })
}

fn ensure_fruit(basket: &mut Option<Fruit>) -> Fruit {
    // `get_or_insert` fills the `Option` *in place* if it's empty, and returns `&mut Fruit`.
    *basket.get_or_insert(Fruit::Apple)
}

fn main() {
    println!(
        "{:?}",
        first_available(None, Some(Fruit::Orange), Some(Fruit::Apple))
    );
    let mut basket = None;
    println!("{:?} {:?}", ensure_fruit(&mut basket), basket);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn or_chain() {
        assert_eq!(
            first_available(None, Some(Fruit::Orange), Some(Fruit::Apple)),
            Some(Fruit::Orange)
        );
        assert_eq!(first_available(None, None, None), None);
    }

    #[test]
    fn lazy_fallback() {
        let mut calls = 0;
        assert_eq!(pick(Some(Fruit::Lemon), &mut calls), Some(Fruit::Lemon));
        pick(None, &mut calls);
        pick(None, &mut calls);
        pick(Some(Fruit::Apple), &mut calls);
        // Only the two `None`s ran the fallback closure.
        assert_eq!(calls, 2);
    }

    #[test]
    fn fills_in_place() {
        let mut empty = None;
        assert_eq!(ensure_fruit(&mut empty), Fruit::Apple);
        assert_eq!(empty, Some(Fruit::Apple));
        let mut full = Some(Fruit::Lemon);
        assert_eq!(ensure_fruit(&mut full), Fruit::Lemon);
        assert_eq!(full, Some(Fruit::Lemon));
    }
}
