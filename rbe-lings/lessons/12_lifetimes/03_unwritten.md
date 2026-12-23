# Why you rarely see them, and `'static`

Every reference has a lifetime, but mostly you don't write it. Early on you had to, everywhere. The
authors saw that people wrote the same patterns again and again, and taught them to the compiler:

1. Each borrowed parameter gets its own lifetime.
2. If there's exactly one, the result has that one: `fn year(date: &str) -> &str`.
3. In a method, the result comes from `&self`: `fn name(&self) -> &str`.

If none of these fits, you get the error from two pages ago, and have to say it yourself.

The third rule is sometimes wrong. If a method gives back part of *another* parameter, you must
write it:

```rust
struct Search {
    word: String,
}

impl Search {
    fn first_line<'t>(&self, text: &'t str) -> Option<&'t str> {
        for line in text.lines() {
            if line.contains(&self.word) {
                return Some(line);
            }
        }
        None
    }
}

fn main() {
    let search = Search { word: String::from("cake") };
    println!("{:?}", search.first_line("tea\nsome cake")); // Some("some cake")
}
```

## `'static`: always there

Text in quotes is part of the program, so it's there from start to end. That lifetime has a fixed
name:

```rust
fn day(n: i32) -> &'static str {
    match n {
        6 | 7 => "weekend",
        _ => "weekday",
    }
}

fn main() {
    println!("{}", day(6));
}
```

> **Footgun** When something doesn't live long enough, the compiler sometimes mentions `'static`.
> Writing it everywhere isn't the answer: it promises that the value is there forever, and then
> your callers can't keep that promise. Usually the answer is to give back a `String`.

## The usual mistake in C

```c,wrong,quiet
const char *euros(int cents) {
    static char text[20]; // one place, shared by all calls
    sprintf(text, "%d.%02d", cents / 100, cents % 100);
    return text;
}

int main(void) {
    printf("%s and %s\n", euros(350), euros(405)); // the same price twice
}
# #include <stdio.h>
```

`static` gets around the problem of a vanishing variable, and brings a new one: the second call
overwrites the first. Several functions in C's own library work like this, `ctime` for example.
