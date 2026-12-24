#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn calculate_area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let rect = Rectangle {
        height: 30,
        width: 40,
    };

    println!(
        "The Area of Rectangle {:?} is: {}",
        rect,
        rect.calculate_area()
    );
}
