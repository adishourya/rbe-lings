// GOAL
//   Use a crate from another package. There are two side by side: `app` is a program, and `money`
//   a library. With a crate from crates.io it's the same, only with a version instead of a path.
//
// DO
//   1. In app/Cargo.toml, below `[dependencies]`, add `money` with the path to its folder.
//   2. Here, make `euros` from that crate known: write `money::euros(...)`, or add a `use` line.
//
// RULES
//   - Leave both files of `money` as they are, and don't write `mod money` here.
//
// PRINTS, when it's right
//   Tea: 3.50

fn main() {
    println!("Tea: {}", euros(350));
}
