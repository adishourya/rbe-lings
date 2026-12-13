// Associated types are *outputs* of the impl: each implementing type picks exactly one `A` and
// one `B`, so naming `C` is enough to know them.
trait Contains {
    type A;
    type B;

    fn contains(&self, a: &Self::A, b: &Self::B) -> bool;
    fn first(&self) -> i32;
    fn last(&self) -> i32;
}

struct Container(i32, i32);

impl Contains for Container {
    type A = i32;
    type B = i32;

    fn contains(&self, a: &i32, b: &i32) -> bool {
        &self.0 == a && &self.1 == b
    }
    fn first(&self) -> i32 {
        self.0
    }
    fn last(&self) -> i32 {
        self.1
    }
}

struct Jar {
    label: String,
    count: i32,
}

impl Contains for Jar {
    type A = String;
    type B = i32;

    fn contains(&self, label: &String, count: &i32) -> bool {
        &self.label == label && &self.count == count
    }
    fn first(&self) -> i32 {
        0
    }
    fn last(&self) -> i32 {
        self.count
    }
}

fn difference<C: Contains>(container: &C) -> i32 {
    container.last() - container.first()
}

fn contains_both<C: Contains>(container: &C, a: &C::A, b: &C::B) -> bool {
    container.contains(a, b)
}

fn main() {
    let c = Container(3, 10);
    println!("difference: {}", difference(&c));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn container() {
        let c = Container(3, 10);
        assert!(contains_both(&c, &3, &10));
        assert!(!contains_both(&c, &10, &3));
        assert_eq!(difference(&c), 7);
    }

    #[test]
    fn jar() {
        let j = Jar {
            label: "mints".to_string(),
            count: 12,
        };
        assert!(contains_both(&j, &"mints".to_string(), &12));
        assert!(!contains_both(&j, &"toffee".to_string(), &12));
        assert_eq!(difference(&j), 12);
    }
}
