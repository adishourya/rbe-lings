// TODO: finish both functions.
// - `order(cups, cakes)` gives back "2 x tea, 1 x cake". Without cake it's only "2 x tea".
// - `stars(n)` gives back a String of `n` stars: stars(3) is "***".

fn order(cups: i32, cakes: i32) -> String {
    let mut text = format!("{cups} x tea");
    // TODO: add the cake, but only if there is any.
    text
}

fn stars(n: i32) -> String {
    let mut text = String::new(); // an empty one
    // TODO
    text
}

fn main() {
    println!("{}", order(2, 1));
    println!("{}", order(2, 0));
    println!("{}", stars(3));
}
