// TODO, part 1: fill in the types, so that the first function compiles.
// TODO, part 2: the two functions after it don't compile. Repair them. The lists are only lent, and
// nothing needs to be cloned.

fn show_types(amounts: &[i32]) {
    for n in amounts {
        let same: __ = n;
        println!("{same}");
    }
    for &n in amounts {
        let same: __ = n;
        println!("{same}");
    }
    let names = [String::from("Ann"), String::from("Ben")];
    for name in &names {
        let same: __ = name;
        println!("{same}");
    }
    for name in names {
        let same: __ = name;
        println!("{same}");
    }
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
    show_types(&[350, 405]);
    println!("{}", highest(&[350, 1200, 405]));
    println!("{}", count_letters(&[String::from("Ann"), String::from("Emma")]));
}
