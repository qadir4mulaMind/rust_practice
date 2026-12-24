#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    dbg!(calculate_area(Rectangle {
        width: 30,
        height: 40
    }));
    
    println!(
        "This Area of {:?} is: {}.",
        Rectangle {
            width: 30,
            height: 40
        },
        calculate_area(Rectangle {
            width: 30,
            height: 40
        })
    );
}

fn calculate_area(rect: Rectangle) -> u32 {
    rect.width * rect.height
}
