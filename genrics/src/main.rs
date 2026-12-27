#[derive(Debug)]
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let point_a = Point { x: 20, y: 30 };
    println!("{:?}", point_a);

    let point_b = Point { x: 10.4, y: 12.9 };
    println!("{:?}", point_b);
}
