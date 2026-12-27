#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let point_a = Point { x: 20, y: 30.5 };
    println!("{:?}", point_a);

    let point_b = Point { x: 10.4, y: "12.3" };
    println!("{:?}", point_b);
}
