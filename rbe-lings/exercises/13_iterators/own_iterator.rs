// TODO:
// - `Fibonacci`: 0, 1, 1, 2, 3, 5... each is the sum of the two before. It never ends.
//   `Fibonacci::new()`.
// - `even_sum(limit)`: all even Fibonacci numbers below the limit, added up. In one chain.
// - `Pages`: goes through a list in pages of a given size: Pages { items: &[1, 2, 3, 4, 5], size:
//   2 } gives &[1, 2], &[3, 4] and &[5].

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
