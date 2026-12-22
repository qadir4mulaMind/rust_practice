use std::cmp::Ordering;
use std::io::{self, Write};
fn main() {
    println!("Guess the number!");

    let secret_number = rand::random_range(1..=100);
    loop {
        println!("Secret number: {secret_number}");

        print!("Please guess the number: ");
        io::stdout().flush().expect("Failed to flush stdout");

        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read user input");

        let guess: u32 = match guess.trim().parse(){
            Ok(num) => num,
            Err(err) => {
                println!("please enter a valid input.");
                continue;
            },
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Equal => {
                println!("You won!.");
                break;
            }
            Ordering::Greater => println!("To Big!."),
            Ordering::Less => println!("Too Small!."),
        }
    }
}
