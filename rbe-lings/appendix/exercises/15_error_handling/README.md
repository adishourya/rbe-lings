# 15 · Error handling

RBE: <https://doc.rust-lang.org/rust-by-example/error.html>

- [`panic`](https://doc.rust-lang.org/rust-by-example/error/panic.html)
- [`abort` & `unwind`](https://doc.rust-lang.org/rust-by-example/error/abort_unwind.html)
- [`Option` & `unwrap`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap.html)
  ([`?`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/question_mark.html),
  [`map`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/map.html),
  [`and_then`](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/and_then.html),
  [defaults](https://doc.rust-lang.org/rust-by-example/error/option_unwrap/defaults.html))
- [`Result`](https://doc.rust-lang.org/rust-by-example/error/result.html)
  ([`map` for `Result`](https://doc.rust-lang.org/rust-by-example/error/result/result_map.html),
  [aliases](https://doc.rust-lang.org/rust-by-example/error/result/result_alias.html),
  [early returns](https://doc.rust-lang.org/rust-by-example/error/result/early_returns.html),
  [introducing `?`](https://doc.rust-lang.org/rust-by-example/error/result/enter_question_mark.html))
- [Multiple error types](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types.html)
  ([`Result`s out of `Option`s](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/option_result.html),
  [defining an error type](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/define_error_type.html),
  [`Box`ing errors](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/boxing_errors.html),
  [other uses of `?`](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/reenter_question_mark.html),
  [wrapping errors](https://doc.rust-lang.org/rust-by-example/error/multiple_error_types/wrap_error.html))
- [Iterating over `Result`s](https://doc.rust-lang.org/rust-by-example/error/iter_result.html)
