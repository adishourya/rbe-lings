use shop::money::euros;
use shop::total;

#[test]
fn a_total_in_euros() {
    assert_eq!(euros(total(&[350, 405, 1])), "7.56");
}

#[test]
fn nothing_costs_nothing() {
    assert_eq!(total(&[]), 0);
}
