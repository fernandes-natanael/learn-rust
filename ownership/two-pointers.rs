fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // Invalid because String will use heap, and with heap we don't know exactly the size of the variable

    // let s2 = s1.clone(); would be a valid line, and you know that it's not the same thing
    println!("{s1}, {s2}");
}

// --> two-pointers.rs:4:16
//  |
// 2 |     let s1 = String::from("hello");
//  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
// 3 |     let s2 = s1;
//  |              -- value moved here
// 4 |     println!("{s1}, {s2}");
//  |                ^^ value borrowed here after move
//  |
// help: consider cloning the value if the performance cost is acceptable
//  |
// 3 |     let s2 = s1.clone();
//  |                ++++++++
//
// error: aborting due to 1 previous error
//
// For more information about this error, try `rustc --explain E0382`.
