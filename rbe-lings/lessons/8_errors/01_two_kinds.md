# Two kinds of trouble

Things go wrong in two ways, and Rust keeps them apart.

**A mistake in the program:** a position that can't exist, a sum that doesn't add up. Going on
would only do more damage, so the program stops. That's a *panic*. You can start one yourself:

```rust
fn day_name(day: i32) -> String {
    match day {
        6 => String::from("Saturday"),
        7 => String::from("Sunday"),
        1..=5 => String::from("a weekday"),
        _ => panic!("there is no day {day}"),
    }
}

fn main() {
    println!("{}", day_name(6));
}
```

A panic prints your message and the line, cleans up all values on the way out, and ends the
program.

**Something that happens in the real world:** the file isn't there, the user typed "abc" for an
amount. The program is fine, and should deal with it. That's what the next page is about: `Result`.

So ask yourself: *can this happen if the program has no mistakes?* If yes, don't panic.

`unwrap` on a `None` panics too, and so does `expect`, with a message of your own. Write down why
you think it can't happen:

```rust
fn main() {
    let list = vec![3, 9, 4];
    let first = list.first().expect("the list is never empty here");
    println!("{first}");
}
```

> **Footgun** In C, a mistake like writing past the end of a list usually *doesn't* stop the
> program. It goes on with damaged data, and saves that to the disk, too. A clean stop is the
> better kind of bad news.
