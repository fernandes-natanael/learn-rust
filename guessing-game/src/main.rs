use rand::prelude::*;
use std::cmp::Ordering;
use std::io;

fn main() {
    println!("Guess the number!");

    let secret = rand::rng().random_range(1..=100);
    loop {
        println!("Input:");

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).expect("Fail to readline");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Insert only numbers!!!");
                continue;
            }
        };

        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("Good guess!");
                break;
            }
        }
    }
}
