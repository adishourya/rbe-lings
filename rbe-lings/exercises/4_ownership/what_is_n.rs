// None of these three compiles. Each time, the loop variable isn't what the function takes it for.
// TODO: find out what it really is (the compiler says so), and repair the loops. The lists are only
// lent, and nothing needs to be cloned.

fn total(amounts: &[i32]) -> i32 {
    let mut sum = 0;
    for n in amounts {
        let cents: i32 = n;
        sum += cents;
    }
    sum
}

fn highest(amounts: &[i32]) -> i32 {
    let mut best = amounts[0];
    for n in amounts {
        if n > best {
            best = n;
        }
    }
    best
}

fn count_letters(names: &[String]) -> usize {
    let mut sum = 0;
    for &name in names {
        sum += name.len();
    }
    sum
}

fn main() {
    println!("{}", total(&[350, 405]));
    println!("{}", highest(&[350, 1200, 405]));
    println!(
        "{}",
        count_letters(&[String::from("Ann"), String::from("Emma")])
    );
}
