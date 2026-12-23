// TODO:
// - `keep(list, wanted)`: your own `filter`: the numbers for which the closure says true.
// - `first_working(tries, action)`: calls `action(1)`, `action(2)`, ... up to `tries`, until one
//   gives Some. Gives back that value.
// - `counter(step)`: gives back a closure. Each call gives the next number: with step 5 it's 5,
//   10, 15... (That one changes something it holds. Which of the three traits is it?)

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
