use std::cmp::Ordering;//
use std::io; // Import the standard input/output library

use rand::Rng;

fn main() {
    println!("Guess the numbers!");

    let secret_number = rand::rng().random_range(1..=100);

    println!("The secret number is: {secret_number}");
    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); // Create a mutable String to hold the user's guess

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");
        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };
      //  let guess: u32 = guess.trim().parse().expect("Please type a number!"); // Convert the guess to a number
        println!("You guessed: {guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            } // End the loop if the guess is correct
        }
    }
}