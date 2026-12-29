// GOAL
//   Calculate how long it takes to pay back a debt, and what it costs.
//
// DO
//   1. Write `repay(debt, monthly)`. Both are cents (i32). Each month, first 1 percent interest is
//      added to the debt (whole cents, drop the rest), and then you pay `monthly`, or the whole
//      debt if it's less than that.
//   2. Give back a tuple of two i32: the number of months until the debt is 0, and the sum of
//      everything you paid. repay(100000, 30000) is (4, 102248).
//   3. If `monthly` is not more than the interest of the first month, the debt never ends. Then
//      give back (0, 0) right away.
//
// RULES
//   - Leave `main` as it is.
//
// The example, month by month:
//     month 1: 100000 + 1000 = 101000, pay 30000, left 71000
//     month 2:  71000 +  710 =  71710, pay 30000, left 41710
//     month 3:  41710 +  417 =  42127, pay 30000, left 12127
//     month 4:  12127 +  121 =  12248, pay 12248, left 0
//
// PRINTS, when it's right
//   4 months, 1022.48 euro
//
// `rbe` also calls your functions with other values than `main` does.

fn main() {
    let (months, paid) = repay(100000, 30000);
    println!("{months} months, {}.{:02} euro", paid / 100, paid % 100);
}
