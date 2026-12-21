# Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

- `fn` declares it, `snake_case` by convention.
- Every parameter **must** be annotated with its type — no inference here.
- `-> Type` declares what comes back. No arrow means it returns `()`.
- Order doesn't matter: Rust finds any function defined anywhere in the scope,
  so you can call one that is defined below `main`.

## How a function returns

### 1. The last expression (the idiomatic way)

The value of the function body's **final expression**, written with **no
semicolon**, is the return value.

```rust
fn five() -> i32 {
    5          // no semicolon → this is the return value
}
```

The semicolon is the whole rule. A semicolon turns an expression into a
*statement*, and statements have no value:

```rust
fn five() -> i32 {
    5;         // error[E0308]: mismatched types — expected i32, found ()
}
```

The error message literally says *"consider removing this semicolon"*.

### 2. `return` for an early exit

`return expr;` exits immediately. Use it to bail out early; for the final value
prefer the bare expression.

```rust
fn classify(n: i32) -> &'static str {
    if n < 0 {
        return "negative";   // early exit
    }
    if n == 0 {
        return "zero";
    }
    "positive"               // final expression
}
```

### 3. Blocks are expressions, so `if`/`match` can *be* the return

Because a block evaluates to its last expression, control flow returns a value
directly — no temporary variable, no `return` needed:

```rust
fn classify(n: i32) -> &'static str {
    if n < 0 {
        "negative"
    } else if n == 0 {
        "zero"
    } else {
        "positive"
    }
}

fn label(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1..=9 => "small",
        _ => "big",
    }
}
```

Every branch must produce the same type, and with `if` used as an expression
the `else` is mandatory — otherwise the missing branch would give `()`.

The same trick works inside a function to initialize a variable:

```rust
let y = {
    let x = 3;
    x + 1        // the block's value — again, no semicolon
};               // y == 4
```

### 4. Returning nothing: the unit type `()`

No `-> ` means the return type is `()`, the empty tuple — "no useful value".

```rust
fn greet(name: &str) {        // same as `-> ()`
    println!("Hello, {name}!");
}
```

A bare `return;` works in such a function and just exits early.

### 5. Returning several values: a tuple

Rust has no multiple return values; return a tuple and destructure it.

```rust
fn min_max(v: &[i32]) -> (i32, i32) {
    let mut lo = v[0];
    let mut hi = v[0];
    for &n in v {
        if n < lo { lo = n }
        if n > hi { hi = n }
    }
    (lo, hi)
}

let (lo, hi) = min_max(&[3, 9, 1]);
```

### 6. Returning "maybe" or "it might fail": `Option` / `Result`

Rust has no `null` and no exceptions, so fallibility shows up *in the return
type* and the caller is forced to handle it.

```rust
fn first_word(s: &str) -> Option<&str> {
    s.split_whitespace().next()
}

fn parse_age(s: &str) -> Result<u32, std::num::ParseIntError> {
    let age: u32 = s.trim().parse()?;   // `?` returns the Err early
    Ok(age)
}
```

`?` is a third way to return: on `Err`/`None` it returns from the function
immediately with that error; otherwise it unwraps the value and goes on.

## Statements vs. expressions (why all of this works)

- **Statement**: performs an action, produces no value — `let x = 5;`, and any
  expression followed by `;`.
- **Expression**: evaluates to a value — `5`, `x + 1`, `foo()`, a `{ }` block,
  an `if`, a `match`.

So `let x = (let y = 6);` is an error: `let` is a statement and has nothing to
assign. And this is why a trailing semicolon silently changes a function's
return type to `()`.

## Gotchas

- A `;` on the last line is the #1 beginner compile error here.
- Parameter types are required; return type is required whenever it isn't `()`.
- All `if`/`match` arms used as a return value must have the same type.
- `return` inside a closure returns from the *closure*, not the enclosing fn.

## Reference

The Rust Book, ch. 3.3 — *Functions*:
https://doc.rust-lang.org/book/ch03-03-how-functions-work.html
