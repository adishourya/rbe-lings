// GOAL
//   Everything together: the expense program, one last time. You decide how to build it. There are
//   four files: main.rs (this one), settings.rs, expense.rs and report.rs. `o` goes through them.
//
// DO
//   1. Finish `main`, so that it prints the report below. `settings` has the budget of each
//      category, in cents. `expenses` has a name, a category and cents in each line.
//   2. Print one line for each category with its total, sorted by category. The name is 8 wide on
//      the left, and the amount 6 wide on the right. Then print a line with the total of
//      everything, in the same way.
//   3. Print how many lines of `expenses` couldn't be read. Empty lines don't count.
//   4. Print the categories that cost more than their budget. A category without a budget can't be
//      over it.
//
// RULES
//   - Announce the three modules here, and use all of them. What goes into which file is up to
//     you.
//   - Implement `FromStr` for at least one of your types, and `Display` for at least one, such as
//     the report.
//   - Leave the two texts as they are. Don't use `unwrap()`, and don't write 10.35 yourself.
//
// PRINTS, when it's right
//   food      7.55
//   travel    2.80
//   total    10.35
//   skipped 1 line
//   over budget: food

fn main() {
    let settings = "# monthly\nfood = 700\ntravel = 5000\n";
    let expenses = "Tea,food,350\nCake,food,405\n\nBus,travel,280\nSoup,food\n";
}
