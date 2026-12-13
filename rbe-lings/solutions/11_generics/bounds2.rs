struct Apple;
struct Mushroom;
struct Toadstool;
struct Rock;

trait Edible {}
trait Poisonous {}

// An empty `impl` is all a marker trait needs: it records a fact about the type that bounds can
// check at compile time.
impl Edible for Apple {}
impl Edible for Mushroom {}
impl Poisonous for Toadstool {}

fn eat<T: Edible>(_: &T) -> &'static str {
    "yum"
}

fn warn<T: Poisonous>(_: &T) -> &'static str {
    "don't eat that!"
}

fn all_same<T: Eq>(items: &[T]) -> bool {
    for item in items {
        if *item != items[0] {
            return false;
        }
    }
    true
}

#[derive(PartialEq, Eq)]
struct Weight(u32);

fn main() {
    println!("an apple: {}", eat(&Apple));
    println!("a toadstool: {}", warn(&Toadstool));
    let _rock = Rock;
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
