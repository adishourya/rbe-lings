// GOAL
//   Find out what the loop variable is when you go through a list that you've borrowed. None of
//   the three functions compiles yet.
//
// DO
//   1. Repair `total(amounts)`: return the sum of all amounts.
//   2. Repair `highest(amounts)`: return the highest amount.
//   3. Repair `count_letters(names)`: return how many letters all names have together.
//
// RULES
//   - Only change what's inside the loops, or the pattern between `for` and `in`.
//   - Don't use `clone` or `to_string`: nothing has to be copied.
//
// PRINTS, when it's right
//   755
//   1200
//   7
//
// `rbe` also calls your functions with other values than `main` does.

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
