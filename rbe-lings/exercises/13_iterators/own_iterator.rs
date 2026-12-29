// GOAL
//   Make two iterators of your own.
//
// DO
//   1. Make a struct `Fibonacci` with `Fibonacci::new()`, and implement `Iterator` for it. It
//      gives 0, 1, 1, 2, 3, 5 and so on: each number is the sum of the two before it. It never
//      ends.
//   2. Write `even_sum(limit)`: the sum of all even Fibonacci numbers below `limit`, in one chain.
//   3. Implement `Iterator` for `Pages`. Each `next()` gives the next `size` items as a slice. The
//      last page may be shorter, and after that it's None.
//
// RULES
//   - Leave the struct `Pages`, `main` and the tests as they are.
//
// PRINTS, when it's right
//   [0, 1, 1, 2, 3, 5, 8, 13]
//   44
//   [1, 2]
//   [3, 4]
//   [5]
//
// `rbe` also runs the tests at the bottom of this file.

struct Pages<'a> {
    items: &'a [i32],
    size: usize,
}

fn main() {
    println!("{:?}", Fibonacci::new().take(8).collect::<Vec<_>>());
    println!("{}", even_sum(100));
    for page in (Pages {
        items: &[1, 2, 3, 4, 5],
        size: 2,
    }) {
        println!("{page:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(
            Fibonacci::new().take(8).collect::<Vec<_>>(),
            vec![0, 1, 1, 2, 3, 5, 8, 13]
        );
        assert_eq!(even_sum(100), 44);
        let mut p = Pages {
            items: &[1, 2, 3, 4, 5],
            size: 2,
        };
        assert_eq!(p.next(), Some(&[1, 2][..]));
        assert_eq!(p.next(), Some(&[3, 4][..]));
        assert_eq!(p.next(), Some(&[5][..]));
        assert_eq!(p.next(), None);
    }
}
