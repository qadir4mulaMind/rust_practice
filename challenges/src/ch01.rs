fn add_one(x: i32) -> i32 {
    x + 1
}

// `f: fn(i32) -> i32` ek function pointer hai
fn do_twice(f: fn(i32) -> i32, arg: i32) -> i32 {
    f(arg) + f(arg)
}

pub fn run() {
    let answer = do_twice(add_one, 5);
    println!("Answer: {answer}"); // Output: 12
}