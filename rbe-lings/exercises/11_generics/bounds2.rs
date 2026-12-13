// Practises: empty ("marker") traits as bounds: a trait with no methods still decides which types
// a generic function accepts. `Eq` from std is one.
// RBE: Generics → Bounds → Testcase: empty bounds

struct Apple;
struct Mushroom;
struct Toadstool;
struct Rock;

trait Edible {}
trait Poisonous {}

// TODO (1): apples and mushrooms are edible, toadstools are poisonous, and a rock is neither.
// Add the three `impl` lines the tests need.

fn eat<T: Edible>(_: &T) -> &'static str {
    "yum"
}

fn warn<T: Poisonous>(_: &T) -> &'static str {
    "don't eat that!"
}

// `Eq` has no methods of its own. It only marks "`==` is a true equivalence", which `f64` can't
// promise (NaN != NaN). `PartialEq` gives `==`.
fn all_same<T: Eq>(items: &[T]) -> bool {
    for item in items {
        if *item != items[0] {
            return false;
        }
    }
    true
}

// TODO (2): `all_same` needs `Weight: Eq`. Derive it. (`Eq` requires `PartialEq`, already derived.)
#[derive(PartialEq)]
struct Weight(u32);

fn main() {
    println!("an apple: {}", eat(&Apple));
    println!("a toadstool: {}", warn(&Toadstool));
    let _rock = Rock;
    // Try it: `eat(&_rock)` doesn't compile, even though `Edible` has nothing inside it.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn foraging() {
        assert_eq!(eat(&Apple), "yum");
        assert_eq!(eat(&Mushroom), "yum");
        assert_eq!(warn(&Toadstool), "don't eat that!");
    }

    #[test]
    fn weights() {
        assert!(all_same(&[Weight(3), Weight(3)]));
        assert!(!all_same(&[Weight(3), Weight(4)]));
        assert!(all_same(&["x", "x", "x"]));
    }
}
