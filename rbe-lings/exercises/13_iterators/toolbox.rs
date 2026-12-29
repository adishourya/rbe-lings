// GOAL
//   Find the right tool for each task among the methods of iterators.
//
// DO
//   1. Finish `is_sorted(list)`: true if no number is smaller than the one before it. An empty
//      list is sorted.
//   2. Finish `total(text)`: "Tea:350,Cake:405" gives Some(755). If one of the parts has no ":" or
//      no number after it, it's None.
//   3. Finish `letters(text)`: count how often each character is in the text, without the spaces.
//   4. Finish `dearest(names, prices)`: give back the name with the highest price, or None if
//      there are none. The first name belongs to the first price, and so on.
//
// RULES
//   - The words `for` and `while` may not be in your code.
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   true false
//   Some(755) None
//   Some(2)
//   Some("cake")
//
// `rbe` also runs the tests at the bottom of this file.

use std::collections::HashMap;

/// Is the list sorted, smallest first?
fn is_sorted(list: &[i32]) -> bool {
    false
}

/// "Tea:350,Cake:405" → the total, or None if one of the parts is wrong.
fn total(text: &str) -> Option<i32> {
    None
}

/// How often each letter is there, without spaces.
fn letters(text: &str) -> HashMap<char, i32> {
    HashMap::new()
}

/// The name with the highest price.
fn dearest<'a>(names: &[&'a str], prices: &[i32]) -> Option<&'a str> {
    None
}

fn main() {
    println!("{} {}", is_sorted(&[1, 2, 2]), is_sorted(&[2, 1]));
    println!(
        "{:?} {:?}",
        total("Tea:350,Cake:405"),
        total("Tea:350,Cake")
    );
    println!("{:?}", letters("a tea").get(&'a'));
    println!("{:?}", dearest(&["tea", "cake"], &[350, 405]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert!(is_sorted(&[1, 2, 2]) && is_sorted(&[]) && !is_sorted(&[1, 3, 2]));
        assert_eq!(total("Tea:350,Cake:405"), Some(755));
        assert_eq!(total("Tea:350,Cake"), None);
        assert_eq!(total("Tea:x"), None);
        let l = letters("a tea");
        assert_eq!(
            (l.get(&'a'), l.get(&'t'), l.get(&' ')),
            (Some(&2), Some(&1), None)
        );
        assert_eq!(
            dearest(&["tea", "cake", "milk"], &[350, 405, 120]),
            Some("cake")
        );
        assert_eq!(dearest(&[], &[]), None);
    }
}
