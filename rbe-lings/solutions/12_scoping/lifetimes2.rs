// The output is tied to `'a` only, so callers know it never borrows from `y`, and `y` may die
// sooner. `y: &'b i32` with a second parameter `'b` says the same; an elided lifetime is always a
// fresh one, so `&i32` is the idiomatic spelling.
fn pick_first<'a>(x: &'a i32, y: &i32) -> &'a i32 {
    println!("ignoring {y}");
    x
}

fn run() -> i32 {
    let outer = 10;
    let result;
    {
        let inner = 20;
        result = pick_first(&outer, &inner);
    }
    *result
}

fn main() {
    println!("{}", run());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_first() {
        assert_eq!(run(), 10);
    }
}
