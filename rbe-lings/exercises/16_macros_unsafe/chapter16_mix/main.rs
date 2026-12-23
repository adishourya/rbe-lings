// Everything together: the expense program, one last time. You decide how to build it. The files
// are only a suggestion, but keep their names.
//
// TODO: `main` gets these two texts. The first are settings: the budget of each category, in
// cents. The second are expenses. Print
//
//     food      7.55
//     travel    2.80
//     total    10.35
//     skipped 1 line
//     over budget: food
//
// - categories are sorted, names 8 wide on the left, amounts 6 on the right
// - lines that can't be read are counted, not fatal; empty lines don't count
// - a category without a budget can't be over it
// - `Cents` or `Expense` has a FromStr, and the report a Display

fn main() {
    let settings = "# monthly\nfood = 700\ntravel = 5000\n";
    let expenses = "Tea,food,350\nCake,food,405\n\nBus,travel,280\nSoup,food\n";
}
