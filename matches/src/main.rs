#[derive(Debug)]
enum UsState {
    Albama,
    Alaska,
}

enum Coin {
    Penny(u8),
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cent(coin: Coin) -> u8 {
    match coin {
        Coin::Penny(value) => {
            println!("This is penny with value: {value}!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(UsState::Alaska) => {
            println!("Hello from Alaska");
            25
        }
        Coin::Quarter(state) => {
            println!("Got quarter of state: {:?}", state);
            25
        }
    }
}

fn add(num1: i32, num2: Option<i32>) -> i32 {
    match num2 {
        Some(i) => num1 + i,
        None => num1,
    }
}

fn main() {
    let coin = Coin::Penny(1);
    println!("The value is: {}", value_in_cent(coin));

    println!("Add result: {}", add(20, Some(90)));
    println!();

    let dice_roll = 3;
    match dice_roll {
        3 => println!("You got a fancy Hat."),
        6 => println!("You fancy heat is removed!"),
        other => println!("Move {dice_roll} steps."),
    }
}
