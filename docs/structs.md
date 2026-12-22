# Structs

A struct groups related values under one name, with a name for each piece.
Working example: [`../rectangle-area/src/main.rs`](../rectangle-area/src/main.rs).

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

let rect = Rectangle { width: 30, height: 50 };
println!("{}", rect.width);
```

Compare with a tuple `(30, 50)`: same data, but nothing says which number is
which. The struct makes `width` and `height` self-documenting, and makes
`Rectangle` a type the compiler can check.

## Creating and changing instances

Field order doesn't matter at creation — the names do. Access with `.`.

Mutability is **per instance, not per field**: there is no `mut width`.

```rust
let mut rect = Rectangle { width: 30, height: 50 };
rect.width = 40;        // ok because the whole binding is `mut`
```

### Field init shorthand

When a variable already has the field's name, write it once:

```rust
fn new_rect(width: u32, height: u32) -> Rectangle {
    Rectangle { width, height }     // not `width: width, height: height`
}
```

### Struct update syntax

Build an instance from another one, overriding some fields:

```rust
let big = Rectangle { width: 100, ..rect };   // height comes from rect
```

`..rect` must come **last**. Careful: this is an assignment, so it **moves**
any non-`Copy` field it takes. With `u32` fields (which are `Copy`) `rect`
stays usable; if a field were a `String`, `rect` would be partially moved.

## Methods: `impl`

Methods are functions defined *in the struct's context*, inside an `impl`
block. The first parameter is always some form of `self`.

```rust
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn perimeter(&self) -> u32 {
        (self.width * 2) + (self.height * 2)
    }
}

rect.area();        // 1500
```

`&self` is shorthand for `self: &Self`, where `Self` is the type the `impl`
is for. (Note the capital `Self` — `&self` is the parameter, `Self` the type.)

### Which `self` to take

This is the [ownership](ownership.md) decision, applied to methods:

| Form | Means | Use when |
| --- | --- | --- |
| `&self` | borrow immutably | just reading fields — the common case |
| `&mut self` | borrow mutably | the method changes the instance |
| `self` | take ownership | the method consumes/transforms the instance |

```rust
impl Rectangle {
    fn scale(&mut self, factor: u32) {      // mutates
        self.width *= factor;
        self.height *= factor;
    }

    fn into_square(self) -> Rectangle {     // consumes — `rect` is gone after
        Rectangle { width: self.width, height: self.width }
    }
}
```

`self` by value is rare; it's for methods that transform the value and don't
want the old one left around.

### Methods can call methods

```rust
impl Rectangle {
    fn is_bigger_than(&self, other: &Rectangle) -> bool {
        self.area() > other.area()      // calling another method on self
    }
}
```

### Associated functions (no `self`)

A function in an `impl` block without `self` isn't a method — it's called on
the *type*, with `::`. Constructors are the usual case:

```rust
impl Rectangle {
    fn square(size: u32) -> Self {
        Self { width: size, height: size }
    }
}

let sq = Rectangle::square(20);     // `::` not `.`
```

`String::from` is exactly this pattern.

### No `->` operator

Rust has no `->`. Method calls **auto-reference and auto-dereference**: it
figures out from the method's signature whether to pass `&`, `&mut`, or the
value. So `rect.area()` works, and if you only have a `Box<Rectangle>` or a
`&Rectangle`, `r.area()` works too — no `(*r).area()`.

You may also have several `impl` blocks for one struct; it's legal and
sometimes tidier.

## Printing a struct: `#[derive(Debug)]`

Structs don't implement `Display`, so `{}` won't work — you'd get
`error[E0277]: Rectangle doesn't implement std::fmt::Display`. Add the derive
and use the debug formatter:

```rust
#[derive(Debug)]
struct Rectangle { width: u32, height: u32 }

println!("{rect:?}");    // Rectangle { width: 30, height: 50 }
println!("{rect:#?}");   // same, pretty-printed over several lines
```

`{:?}` and `{rect:?}` are the same thing — the inline form just names the
variable in the braces, like `{rect}` does for `Display`.

There's also `dbg!`, which prints file and line to **stderr** and returns the
value back:

```rust
let rect = Rectangle {
    width: dbg!(30 * 2),     // prints, then hands 60 to the field
    height: 50,
};
dbg!(&rect);                 // pass a reference so it isn't moved
```

## Other kinds of struct

```rust
struct Color(i32, i32, i32);     // tuple struct — fields by position
let black = Color(0, 0, 0);
println!("{}", black.0);

struct Marker;                   // unit struct — no data at all
```

Tuple structs are useful when names would be noise but you still want a
distinct *type* — `Color(0,0,0)` and `Point(0,0,0)` can't be mixed up.

## Fields and ownership

Prefer **owned** field types, so the struct owns its data and lives as long as
you like:

```rust
struct User {
    username: String,      // owned
    active: bool,
}
```

A reference field needs a lifetime, which you haven't got to yet:

```rust
struct User {
    username: &str,        // error[E0106]: missing lifetime specifier
}
```

## Gotchas

- No per-field `mut`; the whole binding is `mut` or nothing.
- `..other` must be last, and it moves non-`Copy` fields.
- `{}` needs `Display`; use `{:?}` with `#[derive(Debug)]`.
- Methods use `.`, associated functions use `::`.
- `dbg!(x)` takes ownership — write `dbg!(&x)` unless you want the move.

## Reference

The Rust Book, ch. 5 — *Using Structs to Structure Related Data*:
https://doc.rust-lang.org/book/ch05-00-structs.html
