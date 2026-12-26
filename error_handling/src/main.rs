fn main() {
    let r = match divide(4, 0) {
        Ok(num) => num,
        Err(err) => {
            println!("Err {}", err);
            -1
        }
    };
    println!("{}", r);
}

fn divide(x: i32, y: i32) -> Result<i32, String> {
    if y == 0 {
        return Err(String::from("Division is not possible."));
    }
    Ok(x / y)
}
