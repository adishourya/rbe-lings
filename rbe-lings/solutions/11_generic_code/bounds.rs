use std::collections::HashMap;
use std::fmt::Display;
use std::hash::Hash;

/// The items without repeats, in the order they came.
fn unique<T: Eq + Hash + Clone>(items: &[T]) -> Vec<T> {
    let mut seen = HashMap::new();
    let mut result = Vec::new();
    for item in items {
        if !seen.contains_key(item) {
            seen.insert(item, true);
            result.push(item.clone());
        }
    }
    result
}

/// "3 is between 1 and 5"
fn between<T: PartialOrd + Display>(low: T, x: T, high: T) -> String {
    if low <= x && x <= high {
        format!("{x} is between {low} and {high}")
    } else {
        format!("{x} is outside")
    }
}

fn total<T: Into<f64> + Copy>(list: &[T]) -> f64 {
    let mut sum = 0.0;
    for item in list {
        sum += (*item).into();
    }
    sum
}

fn main() {
    println!("{:?}", unique(&["a", "b", "a"]));
    println!("{}", between(1, 3, 5));
    println!("{}", total(&[1.5_f32, 2.0]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(unique(&[3, 1, 3, 2, 1]), vec![3, 1, 2]);
        assert_eq!(between('a', 'c', 'z'), "c is between a and z");
        assert_eq!(between(1, 9, 5), "9 is outside");
        assert_eq!(total(&[1.5_f32, 2.0]), 3.5);
        assert_eq!(total(&[1_i32, 2, 3]), 6.0);
    }
}
