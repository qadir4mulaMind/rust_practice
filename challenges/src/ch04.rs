fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub fn run() {
    // Function pointer variable mein store kiya
    let f: fn(i32, i32) -> i32 = add;

    // Seedha call karo (bina * ke)
    let result = f(5, 3);
    println!("Result: {result}"); // Output: 8
}