# Ownership

Ownership is how Rust manages memory **without a garbage collector and without
manual `free`**. The compiler enforces the rules, so there's no runtime cost.

## The three rules

1. Each value in Rust has an **owner**.
2. There can be only **one owner at a time**.
3. When the owner **goes out of scope**, the value is **dropped**.

Everything below is just these three rules playing out.

## Rule 3: scope

A variable is valid from its declaration to the end of its block.

```rust
{                       // s not valid yet
    let s = String::from("hello");   // s is valid from here
    // do stuff with s
}                       // scope ends — s is dropped here
```

At the closing brace Rust automatically calls `drop` and the heap memory goes
back. Exactly once, exactly at that point — which is why rule 2 has to exist.

### Going out of scope ≠ freeing memory

This is the part that's easy to get wrong. **Every** variable goes out of scope
at the end of its block — but only an *owner* drops a value when it does. A
variable that merely borrows goes out of scope and frees nothing.

Same function, one character apart:

```rust
// BORROWS — the parameter is a reference
fn function(texto: &String) {
    println!("{texto}");
}   // `texto` goes out of scope, but owns nothing → nothing is freed

fn main() {
    let s = String::from("Hello");
    function(&s);        // lends a reference
    println!("{s}");     // ok, `s` is still valid
}   // `s` goes out of scope here — THIS is where the String is dropped
```

```rust
// TAKES OWNERSHIP — the parameter is the value
fn function(texto: String) {
    println!("{texto}");
}   // `texto` goes out of scope AND owns the String → dropped (freed) here

fn main() {
    let s = String::from("Hello");
    function(s);         // ownership moves from `s` into `texto`
    println!("{s}");     // error[E0382]: borrow of moved value: `s`
}   // nothing left to drop — `s` hasn't owned anything since the call
```

| | `&String` (borrow) | `String` (own) |
| --- | --- | --- |
| What's passed | an address | the owner's stack data (ptr/len/cap) |
| Owner during the call | still `main`'s `s` | the parameter `texto` |
| At the function's `}` | reference dies, value untouched | value **dropped** |
| `s` usable afterwards | yes | no — moved |
| Where the free happens | end of `main` | end of `function` |

The mental model: a reference is a *loan*. When the borrower's scope ends the
loan simply expires; the lender still has the thing. When the *owner's* scope
ends, the thing itself is destroyed. The compiler also guarantees the loan can
never outlive the lender — that's what stops dangling pointers.

#### Prefer `&str` over `&String`

In that first version, `&str` is the better parameter type:

```rust
fn function(texto: &str) {
    println!("{texto}");
}

let s = String::from("Hello");
function(&s);          // &String → &str automatically (deref coercion)
function("literal");   // and this now works too
function(&s[0..2]);    // and slices
```

`&String` accepts only a borrowed `String`. `&str` accepts that *plus* string
literals and slices, and costs nothing extra. Same rule generally: take
`&str` not `&String`, `&[T]` not `&Vec<T>`.

#### Scope is lexical, dropping is ordered

```rust
fn main() {
    let a = String::from("first");
    {
        let b = String::from("inner");
        println!("{a} {b}");
    }   // b dropped here — a is not
    println!("{a}");
}   // a dropped here
```

Values are dropped in **reverse** order of declaration, and inner scopes end
first. You can also end a value's life early by moving it out, or explicitly
with `drop(value)` — which is just "move it into a function that does nothing",
exactly the ownership-taking case above.

## Rules 1 + 2: move

For heap data, assigning does **not** copy the data — it transfers ownership.

```rust
let s1 = String::from("hello");
let s2 = s1;            // ownership MOVES to s2

println!("{s1}");       // error[E0382]: borrow of moved value: `s1`
```

A `String` is a pointer + length + capacity on the stack, pointing at bytes on
the heap. Copying `s1` into `s2` copies only the pointer part; both would point
at the same heap bytes, and both would try to free them at the end of scope —
a *double free*. Rust's fix is to invalidate `s1`. This is called a **move**:
it's a shallow copy plus "the old name is dead now".

So there's still only one owner, and the value is dropped exactly once.

### `clone` when you really want a copy

```rust
let s1 = String::from("hello");
let s2 = s1.clone();    // deep copy — heap data duplicated
println!("{s1} {s2}");  // both valid
```

`clone()` is explicit precisely because it can be expensive.

### Stack-only types just copy: the `Copy` trait

```rust
let x = 5;
let y = x;
println!("{x} {y}");    // fine — integers are Copy
```

Types with a known fixed size live entirely on the stack, so copying is cheap
and there is no heap to double-free. They implement `Copy`, and the old
variable stays valid. `Copy` types include:

- all integers, floats, `bool`, `char`
- tuples **if** every element is `Copy` — `(i32, i32)` yes, `(i32, String)` no
- shared references `&T`

Anything that owns heap data (`String`, `Vec<T>`, `Box<T>`) is not `Copy`.

## Ownership and functions

Passing a value to a function moves or copies it, same as assignment:

```rust
fn main() {
    let s = String::from("hello");
    takes_ownership(s);             // s moves into the function
    // println!("{s}");             // error: s is no longer valid

    let x = 5;
    makes_copy(x);                  // i32 is Copy — x still usable
    println!("{x}");
}

fn takes_ownership(some_string: String) {
    println!("{some_string}");
}                                   // some_string dropped here

fn makes_copy(some_integer: i32) {
    println!("{some_integer}");
}
```

Returning a value moves ownership **out**:

```rust
fn gives_ownership() -> String {
    String::from("yours")           // moved out to the caller
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string                        // moved in, then moved back out
}
```

Handing a value in and getting it back just to keep using it is tedious — the
answer is **references** (borrowing), which let a function use a value without
taking ownership:

```rust
fn calculate_length(s: &String) -> usize {
    s.len()
}                                   // s is a reference; nothing is dropped

let s1 = String::from("hello");
let len = calculate_length(&s1);    // s1 still owned by main
```

## Gotchas

- "Moved value" errors are rule 2 talking, not a bug in your code — ask
  "who owns this now?"
- A move isn't slow: only the stack part is copied. It's `clone()` that costs.
- Assigning to an already-initialized variable drops the old value first.
- Putting a value into a `Vec`, struct, or another collection moves it in too.
- Going out of scope only frees if that variable was the *owner* — a `&T`
  parameter dying at a function's `}` frees nothing.
- A move out of a variable is final even if the "new owner" goes out of scope
  first — the original name does not come back.

## Reference

The Rust Book, ch. 4.1 — *What Is Ownership?*:
https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html
