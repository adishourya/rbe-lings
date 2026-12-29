Tests are part of the language: write `#[test]` above a function, and `cargo test` runs it.

<!-- page -->

### When to use which

- **Unit tests**, in the same file: small pieces, including private functions.
- **Integration tests**, in `tests/`: use your library as an outsider would.
- **Documentation tests**: examples in the documentation that are guaranteed to work.

### In C, and why Rust differs

C has no standard for tests. You choose a framework, write a separate program and add it to the
build. Often it doesn't happen.

In Rust it takes three lines, so people do it. `#[cfg(test)]` keeps the tests out of the finished
program. And tests are in the same file because there they can reach the private parts, without your
having to make those public just for testing.
