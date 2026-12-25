#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    fn sqaure(side: u32) -> Self {
        Self {
            width: side,
            height: side,
        }
    }
}
fn main() {
    let rect1 = Rectangle {
        height: 30,
        width: 40,
    };

    let rect2 = Rectangle {
        height: 99,
        width: 40,
    };

    let sq = Rectangle::sqaure(5);

    println!("{:?}", sq);

    println!("Can rect 1 hold rect 2: {}", rect2.can_hold(&rect1));
}
