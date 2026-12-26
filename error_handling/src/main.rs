fn main() {
    let r = divide(4, 0).unwrap();
    println!("{}", r);
}

fn divide(x: i32, y: i32) -> Result<i32, String> {
    if y == 0 {
        return Err(String::from("Division is not possible."));
    }
    Ok(x / y)
}
