fn main() {
    set_bg_color(Color(100, 0, 0));
    move_point(Point(30, 40, 50));
}

fn set_bg_color(color: Color) {
    println!(
        "Setting background color R={}, G={}, B={}",
        color.0, color.1, color.2
    )
}

fn move_point(point: Point) {
    println!(
        "The curser moves x:{}, y:{}, z:{}",
        point.0, point.1, point.2
    )
}
struct Color(u8, u8, u8);
struct Point(u8, u8, u8);
