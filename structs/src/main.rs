fn main() {
    let red = (100, 0, 0);
    set_bg_color(red);
    move_point((30, 40, 50));
}

fn set_bg_color(color: (u8, u8, u8)) {
    println!(
        "Setting background color R={}, G={}, B={}",
        color.0, color.1, color.2
    )
}

fn move_point(point: (u8, u8, u8)) {
    println!(
        "The curser moves x:{}, y:{}, z:{}",
        point.0, point.1, point.2
    )
}
