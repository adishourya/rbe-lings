# The appendix, set aside

These chapters aren't part of the course at the moment: "Rust for Python programmers", and the pages of
Rust by Example with our notes and exercises (22 chapters, 173 exercises). Nothing was deleted.

To put them back, into the same places in the folder above:

1. Move `exercises/*`, `solutions/*`, `lessons/*` and `notes` there.
2. Add `course.toml` to the end of the course's `course.toml`, `info.toml` to its `info.toml`, and the lines
   of `bins.txt` to the `bin` list in `Cargo.toml`.
3. Run `rbe verify`.

`rbe` still knows how to show chapters whose title begins with "Appendix · ".
