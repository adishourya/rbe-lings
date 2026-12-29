use std::fmt::{Debug, Display};

trait DebugInOption {
    fn debug_in_option(self) -> String;
}

// The bound names the type that is actually formatted. `T: Debug` would also work today, but it
// states an indirect fact; `where` lets us bound `Option<T>` directly.
impl<T> DebugInOption for T
where
    Option<T>: Debug,
{
    fn debug_in_option(self) -> String {
        format!("{:?}", Some(self))
    }
}

// Same meaning as inline bounds; the parameter list and the requirements are now read separately.
fn entry<K, V>(key: K, limit: K, value: &V) -> String
where
    K: Display + PartialOrd + Copy,
    V: Debug + Clone,
{
    if key > limit {
        format!("{key}: (too big)")
    } else {
        format!("{key}: {:?}", value.clone())
    }
}

fn main() {
    println!("{}", vec![1, 2, 3].debug_in_option());
    println!("{}", entry(3, 10, &"three"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_option() {
        assert_eq!(vec![1, 2, 3].debug_in_option(), "Some([1, 2, 3])");
        assert_eq!("hi".debug_in_option(), "Some(\"hi\")");
        assert_eq!(Some(5).debug_in_option(), "Some(Some(5))");
    }

    #[test]
    fn entries() {
        assert_eq!(entry(3, 10, &"three"), "3: \"three\"");
        assert_eq!(entry(30, 10, &vec!['x']), "30: (too big)");
    }
}
