# Control flow

## `if`

```rust
if number < 5 {
    println!("small");
} else if number == 5 {
    println!("five");
} else {
    println!("big");
}
```

- No parentheses around the condition.
- The condition **must** be a `bool`. Rust does not coerce — `if number { }`
  with an integer is `error[E0308]: expected bool, found integer`. Write
  `if number != 0 { }`.
- Braces are mandatory, even for a one-liner.

`if` is an expression, so it can produce a value (see
[functions.md](functions.md) for how that doubles as a return):

```rust
let n = if condition { 5 } else { 6 };
```

Both arms must have the same type, and the `else` is required — without it the
missing branch would be `()`.

## The three loops

Rust has exactly **three** loop keywords: `loop`, `while`, and `for`.

### 1. `loop` — forever, until you `break`

```rust
loop {
    println!("again!");
    break;
}
```

Its special power: **`break` can carry a value out**, so `loop` is an
expression. This is the idiomatic "retry until it works" shape.

```rust
let mut counter = 0;

let result = loop {
    counter += 1;
    if counter == 10 {
        break counter * 2;   // the value of the whole loop
    }
};                           // result == 20
```

### 2. `while` — loop while a condition holds

```rust
let mut number = 3;

while number != 0 {
    println!("{number}!");
    number -= 1;
}
println!("LIFTOFF!!!");
```

It is just `loop` + `if … break` with nicer syntax. Use it when the condition,
not a collection, decides when to stop.

There is also **`while let`**, which loops as long as a pattern keeps matching:

```rust
let mut stack = vec![1, 2, 3];

while let Some(top) = stack.pop() {
    println!("{top}");       // 3, 2, 1 — stops when pop() returns None
}
```

### 3. `for` — iterate over anything iterable

The one you'll reach for ~90% of the time. It can't go out of bounds and it
doesn't need an index variable, so it's both safer and faster than indexing in
a `while`.

```rust
let a = [10, 20, 30, 40, 50];

for element in a {
    println!("the value is: {element}");
}
```

With a range, and `.rev()` to go backwards:

```rust
for number in (1..4).rev() {
    println!("{number}!");   // 3! 2! 1!
}
```

Ranges: `1..4` excludes the end (1, 2, 3), `1..=4` includes it (1, 2, 3, 4).

Three ways to iterate a collection, which is really a borrowing choice:

```rust
for x in &v      { }   // &T      — borrow, v still usable after
for x in &mut v  { }   // &mut T  — borrow mutably, can change elements
for x in v       { }   // T       — consume v, moved, can't use it again
```

Handy companions: `.enumerate()` for `(index, value)`, `.zip()` to walk two
collections together.

```rust
for (i, c) in "abc".chars().enumerate() {
    println!("{i}: {c}");
}
```

## Controlling a loop from inside

- `break` — leave the loop (`break value;` only in `loop`).
- `continue` — skip to the next iteration.
- **Labels** — with nested loops, `'name:` lets `break`/`continue` target an
  outer loop instead of the innermost one:

```rust
'outer: for i in 0..5 {
    for j in 0..5 {
        if i * j > 6 {
            break 'outer;    // leaves both loops
        }
    }
}
```

## Quick guide

| You want                            | Use         |
| ----------------------------------- | ----------- |
| Walk a collection or a range        | `for`       |
| Repeat while a condition is true    | `while`     |
| Repeat while a pattern matches      | `while let` |
| Repeat until something breaks out   | `loop`      |
| Get a value out of the loop itself  | `loop` + `break value` |

## Reference

The Rust Book, ch. 3.5 — *Control Flow*:
https://doc.rust-lang.org/book/ch03-05-control-flow.html
