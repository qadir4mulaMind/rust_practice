fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}

pub fn run() {
    let f = 98.6;
    let c = 37.0;

    println!("{f}°F is {:.2}°C", fahrenheit_to_celsius(f));
    println!("{c}°C is {:.2}°F", celsius_to_fahrenheit(c));
}