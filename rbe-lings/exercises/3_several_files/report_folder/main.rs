// GOAL
//   Reach modules in a folder. There are four files: main.rs (this one), report.rs,
//   report/monthly.rs and report/yearly.rs. `o` goes through them.
//
// DO
//   1. In report.rs, announce `monthly` and `yearly`, so that `main` can reach both.
//   2. In report.rs, pass on `monthly::print` under the name `print_month`, with
//      `pub use ... as ...`.
//   3. In report/yearly.rs, make `print` reachable from outside. (report/monthly.rs is already
//      right.)
//
// RULES
//   - Leave main.rs as it is, and leave what the functions do as it is.
//
// PRINTS, when it's right
//   March: 120.00
//   Year: 1440.00
//   March: 120.00

mod report;

fn main() {
    report::monthly::print(12000);
    report::yearly::print(12000);
    report::print_month(12000); // the shorter way in
}
