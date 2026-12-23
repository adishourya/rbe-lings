use std::collections::HashMap;

/// Is the list sorted, smallest first?
fn is_sorted(list: &[i32]) -> bool {
    list.windows(2).all(|pair| pair[0] <= pair[1])
}

/// "Tea:350,Cake:405" → the total, or None if one of the parts is wrong.
fn total(text: &str) -> Option<i32> {
    let amounts: Option<Vec<i32>> = text
        .split(',')
        .map(|part| part.split_once(':')?.1.parse().ok())
        .collect();
    Some(amounts?.iter().sum())
}

/// How often each letter is there, without spaces.
fn letters(text: &str) -> HashMap<char, i32> {
    text.chars()
        .filter(|c| !c.is_whitespace())
        .fold(HashMap::new(), |mut counts, c| {
            *counts.entry(c).or_insert(0) += 1;
            counts
        })
}

/// The name with the highest price.
fn dearest<'a>(names: &[&'a str], prices: &[i32]) -> Option<&'a str> {
    let (name, _) = names.iter().zip(prices).max_by_key(|(_, cents)| **cents)?;
    Some(*name)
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
