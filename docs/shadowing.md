# Shadowing

Shadowing is declaring a **new** variable with the same name as an existing one.
The new binding *hides* (shadows) the old one from that point on.

```rust
let x = 5;
let x = x + 1;   // new variable, also called x
```

The `let` keyword is required. Without it you get an assignment, and assigning
to an immutable binding is a compile error.

## 1. It looks like "changing" an immutable variable — but it isn't

```rust
let x = 5;
let x = x + 1;      // ok: a second variable named x
println!("{x}");    // 6
```

```rust
let x = 5;
x = x + 1;          // error[E0384]: cannot assign twice to immutable variable
```

The first `x` still exists in memory for as long as something refers to it; it
is just no longer reachable *by that name*. So the value didn't change — the
name was rebound to a different value.

### Shadowing vs. `mut`

|                         | `let mut x = 5; x = 6;` | `let x = 5; let x = 6;` |
| ----------------------- | ----------------------- | ----------------------- |
| How many variables      | one, mutated            | two, second hides first |
| Can change the type     | no                      | yes                     |
| Needs `let`             | no (only on declaration)| yes, every time         |
| Still immutable after   | no, stays mutable       | yes, each is immutable  |

Use `mut` when a value genuinely changes over time (a counter, a buffer).
Use shadowing when you are *transforming* a value and want to keep one good
name for it.

## 2. Scope: shadowing ends when the scope ends

A shadow declared inside a block only lives inside that block. When the block
ends, the name goes back to the previous binding.

```rust
fn main() {
    let x = 5;
    let x = x + 1;          // x == 6

    {
        let x = x * 2;      // inner x == 12
        println!("inner: {x}");
    }                       // inner x dropped here

    println!("outer: {x}"); // 6 — back to the previous binding
}
```

```text
inner: 12
outer: 6
```

(Runnable version: [`../variables/shadowing.rs`](../variables/shadowing.rs))

## 3. Shadowing can change the type

This is the main thing `mut` cannot do.

```rust
let spaces = "   ";          // &str
let spaces = spaces.len();   // usize
```

With `mut` this fails, because a variable's type is fixed for its whole life:

```rust
let mut spaces = "   ";
spaces = spaces.len();       // error[E0308]: mismatched types
```

The common real-world case is parsing input, where you want the same name for
the raw text and the parsed value:

```rust
let guess = "42";                              // &str
let guess: u32 = guess.trim().parse().unwrap(); // u32
```

## Gotchas

- `let` is mandatory — shadowing is a *declaration*, not an assignment.
- Shadowing takes effect from the `let` onward, so a shadow cannot be used
  earlier in the same block.
- Function parameters can be shadowed too: `fn f(s: String) { let s = s.trim(); }`.
- Overused, it hurts readability: if the two values mean different things, give
  them different names.

## Reference

The Rust Book, ch. 3.1 — *Variables and Mutability → Shadowing*:
https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html#shadowing
