fn main() {
    let tea = 350;
    let cake = 405;
    let total = tea + cake;

    println!("{:<8}{:>6}.{:02}", "Tea", tea / 100, tea % 100);
    println!("{:<8}{:>6}.{:02}", "Cake", cake / 100, cake % 100);
    println!("{:<8}{:>6}.{:02}", "Total", total / 100, total % 100);
}
