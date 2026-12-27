#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

impl<T, U> Point<T, U> {
    fn new(x: T, y: U) -> Self {
        Self { x, y }
    }
}

fn main() {
    let point_a = Point::new(12, 13.6);
    println!("{:?}", point_a);

    let point_b = Point::new(12.5, "12.7");
    println!("{:?}", point_b);
}
