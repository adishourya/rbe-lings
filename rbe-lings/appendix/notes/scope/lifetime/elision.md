Good news: you usually leave lifetimes out. The compiler fills in the common patterns itself.

<!-- page -->

### The rules, in ordinary words

1. Every reference that goes in gets its own lifetime.
2. If only one goes in, the result comes from that one.
3. If it's a method with `&self`, the result comes from `self`.

If that doesn't settle it, you have to write it yourself, as with `longest` and its two inputs.

### Why Rust does it this way

In early versions you had to write them all. The authors looked at a lot of existing code, found
that most of it followed the same few patterns, and made those the rule. The compiler doesn't guess:
if no rule applies, it asks. Clever guessing would mean that a small change in the function could
change its signature without your noticing.
