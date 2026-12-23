# Modules inside modules: folders

A module can have modules of its own. `report` may have a part for the month and one for the year:

```text
main.rs
report.rs            mod monthly;  and  mod yearly;  go in here
report/
├── monthly.rs
└── yearly.rs
```

The rule stays the same, one step deeper. `main.rs` announces `report`, and `report.rs` announces
what's in the folder `report`:

```rust,ignore
// main.rs
mod report;

fn main() {
    report::monthly::print(3);
}
```

```rust,ignore
// report.rs
pub mod monthly; // public: main may go in
mod yearly; // private: only report itself may use it
```

```rust,ignore
// report/monthly.rs
pub fn print(month: i32) {
    println!("Report for month {month}");
}
```

To get to `report::monthly::print` from outside, **every step** has to be public: the module
`monthly` and the function `print`. `report` itself needs no `pub`, since it sits right next to
`main`.

## A shorter way in

Users of `report` shouldn't have to know how you divided it up. `pub use` passes something on:

```rust,ignore
// report.rs
mod monthly;
pub use monthly::print; // now main can write report::print(3)
```

> **Curious?** Other people's programs may have a file `report/mod.rs`. That's the older way to
> write `report.rs`, and it means exactly the same. Then all your tabs are called `mod.rs`, which
> is why the new way came.
