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
    // TODO: the first of `a`, `b`, `c` that is a `Some`, or `None`. Use `or`.
    todo!()
}

fn pick(primary: Option<Fruit>, fallback_calls: &mut u32) -> Option<Fruit> {
    // The closure only runs when `primary` is `None`.
    primary.or_else(|| {
        *fallback_calls += 1;
        Some(Fruit::Kiwi)
    })
}

fn ensure_fruit(basket: &mut Option<Fruit>) -> Fruit {
    // TODO: if `basket` is empty, put an `Apple` in it. Return the fruit in the basket.
    // Use `get_or_insert`: it returns a `&mut Fruit`.
    todo!()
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
        // TODO: how many times did the fallback closure run? Predict, then submit.
        assert_eq!(calls, 0);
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
