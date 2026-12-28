// `num: &mut i32` matlab hum x ka address (reference) le rahe hain
fn change_value(num: &mut i32) {
    *num = 100; // C ki tarah dereference (*) karke value badal di
}

pub fn run() {
    let mut x = 10;
    change_value(&mut x); // Address pass kiya (Call by reference)
    println!("x ab hai: {x}"); // Output: 100
}