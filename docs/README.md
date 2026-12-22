# Rust core concepts

Notes on the concepts I want to really understand.

- [Shadowing](shadowing.md) — redeclaring a name with `let`: rebinding, scope, type changes
- [Functions](functions.md) — parameters, statements vs expressions, and every way a function returns
- [Control flow](control-flow.md) — `if` as an expression, and the three loops: `loop`, `while`, `for`
- [Ownership](ownership.md) — the three rules: one owner, moves, and drop at end of scope
- [The slice type](slices.md) — `&str` and `&[T]`: borrowed views that the compiler keeps in sync
- [Structs](structs.md) — fields, `impl` blocks, `&self` vs `self`, and `#[derive(Debug)]`
