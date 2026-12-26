fn main() {
    let op = Some(1);
    let x = 2;

    let sum = x + op.unwrap();

    println!("Some is: {sum}");
}
