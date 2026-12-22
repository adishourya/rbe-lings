So far you've used types that others made. Now you make your own, and there are two kinds:

- A **struct** is this **and** that. A person has a name *and* an age.
- An **enum** is this **or** that. A payment is by card *or* in cash.

That one word, "and" or "or", is almost the whole decision.

<!-- page -->

### Struct or enum?

Say in one sentence what the thing is, and listen for the word:

| Sentence | Type |
| --- | --- |
| "A book has a title **and** an author **and** a price" | struct |
| "A traffic light is red **or** yellow **or** green" | enum |
| "An order is waiting, **or** shipped, **or** cancelled" | enum with data |
| "There's a result, **or** there isn't" | `Option`, a ready-made enum |

Often you use both together. An order is a struct (it has a number *and* a customer *and* a status),
and its status is an enum:

```rust
struct Order {
    number: u32,
    customer: String,
    status: Status,
}

enum Status {
    Waiting,
    Shipped { tracking: String },
    Cancelled { reason: String },
}

fn describe(order: &Order) -> String {
    let what = match &order.status {
        Status::Waiting => "is waiting".to_string(),
        Status::Shipped { tracking } => format!("was shipped, tracking number {tracking}"),
        Status::Cancelled { reason } => format!("was cancelled: {reason}"),
    };
    format!("Order {} for {} {what}", order.number, order.customer)
}

fn main() {
    let status = Status::Shipped { tracking: "RB123".to_string() };
    let order = Order { number: 7, customer: "Ada".to_string(), status };
    println!("{}", describe(&order));
}
```

### The sign that you need an enum

In Python you might write a class with `status`, `tracking` and `cancel_reason`, where some are
`None` depending on the status. Then nothing stops an order from being cancelled *and* having a
tracking number. When fields are only valid *sometimes*, those are separate cases, and an enum
describes them exactly: a tracking number exists only in `Shipped`. Rust programmers call this
"making illegal states unrepresentable".

### What C has

`struct` is almost the same. C's `enum` is only a list of named integers and can't carry data. The
next pages compare them in detail.
