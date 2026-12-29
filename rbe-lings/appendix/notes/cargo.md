Cargo fetches libraries, builds, tests and runs. Think of `pip`, `venv` and `pytest` in one command
that everybody uses.

<!-- page -->

### In C, and why Rust has it

C has no standard for this. There's `make`, CMake, Meson and others, and libraries come from your
Linux distribution or are copied into the project. Getting someone else's C project to build can
take an afternoon.

Rust's authors had seen this, and also what Ruby and JavaScript gained from having a single tool. So
Cargo was part of the plan before Rust 1.0. `Cargo.lock` records the exact version of everything, so
a build gives the same on your computer as on somebody else's.

The other side of the coin: adding a library is so easy that you soon have a hundred. Each is code
you trust.
