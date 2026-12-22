# The slice type

A **slice** is a reference to a *contiguous run of elements* inside a
collection, instead of to the whole thing. Like any reference, it **does not
own** its data — so the rules in [ownership.md](ownership.md) apply: the slice
borrows, the original keeps ownership, and nothing is freed when the slice goes
out of scope.

## String slices: `&str`

```rust
let s = String::from("hello world");

let hello = &s[0..5];   // "hello"
let world = &s[6..11];  // "world"
```

`&s[0..5]` means: a reference starting at byte 0, 5 bytes long. It's a pointer
plus a length — no copying, no new allocation.

```text
s ──> [ h e l l o   w o r l d ]
        ^-------^
        hello = ptr to index 0, len 5
```

Shorthand, all equivalent where the ends line up:

```rust
let s = String::from("hello");

&s[0..2]  == &s[..2];    // drop a leading 0
&s[3..5]  == &s[3..];    // drop a trailing len
&s[0..5]  == &s[..];     // the whole string as a slice
```

### String literals *are* slices

```rust
let s = "Hello, world!";   // s: &'static str
```

A literal is a slice pointing into the compiled binary. That's why it's
immutable and why it costs nothing to pass around — and it's the reason
`&str` parameters accept both literals and borrowed `String`s.

## Array slices

The same syntax works on arrays, `Vec`, and anything else contiguous:

```rust
let a = [1, 2, 3, 4, 5];

let slice = &a[1..3];          // &[i32] — [2, 3]
assert_eq!(slice, &[2, 3]);

let v = vec![1, 2, 3, 4, 5];
let slice = &v[2..];           // &[i32] — [3, 4, 5]
```

`&[T]` is to `Vec<T>` what `&str` is to `String`: the borrowed view of an owned
buffer.

## Why slices exist: they stay in sync with their data

The classic problem — return the first word of a string. Without slices you'd
return an index:

```rust
fn first_word(s: &String) -> usize {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }
    s.len()
}

let mut s = String::from("hello world");
let word = first_word(&s);   // 5
s.clear();                   // s is now "" — `word` is still 5, now meaningless
```

That index is a fact about a string that no longer exists, and the compiler
can't help you: `word` is just a number. With a slice, it can:

```rust
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    &s[..]
}

let mut s = String::from("hello world");
let word = first_word(&s);   // immutable borrow starts here
s.clear();                   // error[E0502]: cannot borrow `s` as mutable
println!("{word}");          // ...because it is also borrowed as immutable
```

`clear()` needs `&mut s`, but `word` still holds an immutable borrow — so Rust
rejects it at compile time. **The slice is tied to the data it points into**,
and the borrow checker keeps the two consistent. This is the whole point.

(Note the signature is `&str`, not `&String` — see
[ownership.md](ownership.md#prefer-str-over-string).)

## Gotchas

### Byte indices, not characters

String slices index **bytes**, and Rust strings are UTF-8, so a multi-byte
character can be cut in half:

```rust
let s = String::from("olá");     // 4 bytes: o, l, then á (2 bytes)
let bad = &s[0..3];              // panics: byte index 3 is not a char boundary
```

That's a runtime panic, not a compile error. For text, prefer `.chars()`,
`.char_indices()`, or `.split_whitespace()` over manual ranges.

### Out of range panics

```rust
let a = [1, 2, 3];
let s = &a[1..10];               // panics: range end index 10 out of range
```

Use `.get(1..10)` to get an `Option<&[T]>` instead of a panic.

### A slice is a borrow, so the usual rules apply

- You can have many `&[T]` at once, or one `&mut [T]`, never both.
- The slice can't outlive what it points into.
- Pushing to a `Vec` while a slice of it is alive won't compile — a realloc
  would leave the slice dangling.

## Quick guide

| Owned         | Borrowed slice | Use the slice in |
| ------------- | -------------- | ---------------- |
| `String`      | `&str`         | function params, return values, read-only views |
| `Vec<T>`      | `&[T]`         | same |
| `[T; N]`      | `&[T]`         | same |

Rule of thumb: **take the slice, return the slice, own only when you must.**

## Reference

The Rust Book, ch. 4.3 — *The Slice Type*:
https://doc.rust-lang.org/book/ch04-03-slices.html
