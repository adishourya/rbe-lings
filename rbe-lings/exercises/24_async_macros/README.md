# 24 · Async & Procedural Macros

Beyond the book: how `async`/`await` works underneath (futures, wakers, executors), tokio, and
writing procedural macros with `syn` and `quote`.

Lessons (in `lessons/24_async_macros/`):

1. The Future trait by hand (`async_future1`, `async_future2`)
2. Writing block_on (`async_block_on1`, `async_block_on2`)
3. What async/await desugars to (`async_desugar1`, `async_desugar2`)
4. A tiny task executor (`async_executor1`, `async_executor2`)
5. Tokio: runtimes, tasks and JoinHandles (`async_tokio1`, `async_tokio2`)
6. Tokio: join!, select!, channels and blocking (`async_tokio3`, `async_tokio4`, `async_tokio5`)
7. Procedural macros with syn and quote (`pm_quote1`, `pm_derive1`)
8. Derives that read fields and attributes (`pm_builder1`, `pm_attrs1`)
9. Reporting errors from a macro (`pm_errors1`)

Further reading: [the Async Book](https://rust-lang.github.io/async-book/),
[the tokio tutorial](https://tokio.rs/tokio/tutorial),
[the Reference on procedural macros](https://doc.rust-lang.org/reference/procedural-macros.html),
[`syn`](https://docs.rs/syn) and [`quote`](https://docs.rs/quote).
