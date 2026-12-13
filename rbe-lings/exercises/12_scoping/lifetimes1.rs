// Practises: lifetimes: a borrow must end before the value it borrows from is dropped.
// RBE: Scoping rules → Lifetimes
//
// TODO: both functions fail with "`...` does not live long enough". For each, find where the
// borrowed value is dropped (the end of its block) and where the borrow is still used after
// that. Then fix it with a small change, without `.clone()`.

fn shortest_name_len() -> usize {
    let shortest: &String;
    {
        let names = [String::from("Ferris"), String::from("Bo")];
        shortest = &names[1];
    }
    // (1) `names` was dropped at the `}` above, so `shortest` would point into freed memory.
    // Move one line so that `names` lives long enough.
    shortest.len()
}

fn last_square(n: i32) -> i32 {
    let mut last: &i32 = &0;
    for i in 1..=n {
        let square = i * i;
        // (2) `square` lives only for one loop iteration. We don't need a reference here at all:
        // make `last` hold the number itself (change the `let` and this line).
        last = &square;
    }
    *last
}

fn main() {
    println!("{} {}", shortest_name_len(), last_square(4));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlives() {
        assert_eq!(shortest_name_len(), 2);
        assert_eq!(last_square(4), 16);
        assert_eq!(last_square(0), 0);
    }
}
