// GOAL
//   Write functions that take a closure, and one that gives one back.
//
// DO
//   1. Write `keep(list, wanted)`: it takes a `&[i32]` and a closure, and gives back a `Vec<i32>`
//      with the numbers for which the closure says true. The closure gets the number itself, an
//      i32.
//   2. Write `first_working(tries, action)`: it calls `action(1)`, `action(2)` and so on, up to
//      and including `action(tries)`. As soon as one gives a Some, it stops and gives back that
//      Some. If none does, it gives back None. The value can be of any type, and the closure may
//      change something.
//   3. Write `counter(step)`: it gives back a closure. The first call gives `step`, the second
//      twice that, and so on: 5, 10, 15 for step 5.
//
// RULES
//   - Leave `main` and the tests as they are.
//
// PRINTS, when it's right
//   [2, 4]
//   Some(4)
//   5 10 15
//
// `rbe` also runs the tests at the bottom of this file.

fn main() {
    println!("{:?}", keep(&[1, 2, 3, 4], |n| n % 2 == 0));
    println!(
        "{:?}",
        first_working(5, |n| if n * n > 10 { Some(n) } else { None })
    );
    let mut next = counter(5);
    println!("{} {} {}", next(), next(), next());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(keep(&[1, 2, 3, 4], |n| n > 2), vec![3, 4]);
        let mut calls = 0;
        let found = first_working(9, |n| {
            calls += 1;
            if n == 3 { Some("third") } else { None }
        });
        assert_eq!((found, calls), (Some("third"), 3));
        assert_eq!(first_working(2, |_| None::<i32>), None);
        let (mut a, mut b) = (counter(5), counter(1));
        assert_eq!((a(), a(), b(), a()), (5, 10, 1, 15));
    }
}
