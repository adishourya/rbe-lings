fn evens(n: i32) -> Vec<i32> {
    let mut list = Vec::new();
    for i in 1..=n {
        if i % 2 == 0 {
            list.push(i);
        }
    }
    list
}

fn at(list: &[i32], position: usize) -> i32 {
    match list.get(position) {
        Some(n) => *n,
        None => 0,
    }
}

fn without_zeros(list: &[i32]) -> Vec<i32> {
    let mut kept = Vec::new();
    for n in list {
        if *n != 0 {
            kept.push(*n);
        }
    }
    kept
}

fn main() {
    println!("{:?}", evens(9));
    println!("{} {}", at(&[5, 6], 1), at(&[5, 6], 9));
    println!("{:?}", without_zeros(&[350, 0, 1200, 0]));
}
