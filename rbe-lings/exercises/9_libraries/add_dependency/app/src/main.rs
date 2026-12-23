// Two packages side by side: `app` is a program, `money` a library. This works the same with a
// crate from crates.io, only with a version instead of a path.
//
// TODO: make `app` depend on `money` (in app/Cargo.toml), and print "Tea: 3.50" with `euros` from
// it.

fn main() {
    println!("Tea: {}", euros(350));
}
