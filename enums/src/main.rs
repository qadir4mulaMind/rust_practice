fn main() {
    let op: Option<i32> = None;
    let x = 2;

    let sum = x + op.unwrap_or(0);

    println!("Some is: {sum}");
}