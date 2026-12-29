// Practises: `Option::map` to transform the value inside a `Some` and pass `None` through.
// RBE: Error handling → Option & unwrap → Combinators: map

#[derive(Debug, PartialEq)]
enum Food {
    Apple,
    Carrot,
    Potato,
}

#[derive(Debug, PartialEq)]
struct Peeled(Food);
#[derive(Debug, PartialEq)]
struct Chopped(Food);
#[derive(Debug, PartialEq)]
struct Cooked(Food);

// The long way, for comparison. Clippy would flag this `match` (and suggest `map`), so the
// lint is switched off for this one function.
#[allow(clippy::manual_map)]
fn peel(food: Option<Food>) -> Option<Peeled> {
    match food {
        Some(food) => Some(Peeled(food)),
        None => None,
    }
}

fn chop(peeled: Option<Peeled>) -> Option<Chopped> {
    // The closure's parameter is a pattern, so it can unpack the tuple struct directly.
    peeled.map(|Peeled(food)| Chopped(food))
}

fn cook(chopped: Option<Chopped>) -> Option<Cooked> {
    chopped.map(|Chopped(food)| Cooked(food))
}

fn process(food: Option<Food>) -> Option<Cooked> {
    // A tuple struct's name is also a function: `Peeled` is `fn(Food) -> Peeled`.
    food.map(Peeled)
        .map(|Peeled(f)| Chopped(f))
        .map(|Chopped(f)| Cooked(f))
}

fn main() {
    println!("{:?}", cook(chop(peel(Some(Food::Apple)))));
    println!("{:?}", process(Some(Food::Potato)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_by_step() {
        assert_eq!(
            chop(Some(Peeled(Food::Carrot))),
            Some(Chopped(Food::Carrot))
        );
        assert_eq!(cook(Some(Chopped(Food::Apple))), Some(Cooked(Food::Apple)));
        assert_eq!(chop(None), None);
        assert_eq!(cook(None), None);
    }

    #[test]
    fn all_at_once() {
        assert_eq!(process(Some(Food::Potato)), Some(Cooked(Food::Potato)));
        assert_eq!(process(None), None);
        assert_eq!(
            process(Some(Food::Apple)),
            cook(chop(peel(Some(Food::Apple))))
        );
    }
}
