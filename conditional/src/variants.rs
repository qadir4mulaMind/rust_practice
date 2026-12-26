pub fn run() {
    let n = 15;

    let label = match n {
        x if x % 15 == 0 => "FizzBuzz",
        x if x % 3 == 0 => "Fizz",
        x if x % 5 == 0 => "Buzz",
        _ => "Other",
    };

    println!("{label}");
}
