// src/temprature_conversion.rs
pub fn run() {
    let f = 98.6;
    let c = (f - 32.0) * 5.0 / 9.0;
    println!("{f}°F is {c:.2}°C");
}
