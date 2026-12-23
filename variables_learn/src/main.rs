
fn main() {
    println!("{}", add(5, 6));
    println!("{}", is_even(7));
}

fn add(x: u8, y: u8) -> u8{
    x + y
}

fn is_even(x: u32) -> bool{
    if x % 2 == 0{
        return true;
    }
    false
}