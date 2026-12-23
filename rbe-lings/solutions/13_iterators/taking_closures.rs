fn keep(list: &[i32], wanted: impl Fn(i32) -> bool) -> Vec<i32> {
    let mut kept = Vec::new();
    for n in list {
        if wanted(*n) {
            kept.push(*n);
        }
    }
    kept
}

fn first_working<T>(tries: i32, mut action: impl FnMut(i32) -> Option<T>) -> Option<T> {
    for n in 1..=tries {
        let result = action(n);
        if result.is_some() {
            return result;
        }
    }
    None
}

fn counter(step: i32) -> impl FnMut() -> i32 {
    let mut n = 0;
    move || {
        n += step;
        n
    }
}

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
