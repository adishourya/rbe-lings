struct Fibonacci {
    a: i32,
    b: i32,
}

impl Fibonacci {
    fn new() -> Self {
        Self { a: 0, b: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        let now = self.a;
        self.a = self.b;
        self.b += now;
        Some(now)
    }
}

fn even_sum(limit: i32) -> i32 {
    Fibonacci::new()
        .take_while(|n| *n < limit)
        .filter(|n| n % 2 == 0)
        .sum()
}

struct Pages<'a> {
    items: &'a [i32],
    size: usize,
}

impl<'a> Iterator for Pages<'a> {
    type Item = &'a [i32];

    fn next(&mut self) -> Option<&'a [i32]> {
        if self.items.is_empty() {
            return None;
        }
        let end = self.size.min(self.items.len());
        let page = &self.items[..end];
        self.items = &self.items[end..];
        Some(page)
    }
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
