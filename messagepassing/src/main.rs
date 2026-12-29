mod m1;
mod m2;
mod m3;
mod m4;
fn main() {
    m1::run();
    println!();
    m2::run();

    println!("Start again............");

    m3::run();

    println!();

    println!("Mutliple producer single consumer.........");
    m4::run();
}
