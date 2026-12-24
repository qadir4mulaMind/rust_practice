struct Rectangle {
    width: u32,
    height: u32,
}
fn main() {
    println!(
        "This Area is: {}.",
        calculate_area(Rectangle {
            width: 30,
            height: 40
        })
    );
}

fn calculate_area(rect: Rectangle) -> u32 {
    rect.width * rect.height
}
