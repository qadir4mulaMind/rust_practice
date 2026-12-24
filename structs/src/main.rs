fn main() {
    println!("This Area is: {}.", calculate_area((30, 40)));
}

fn calculate_area(dimension: (u32, u32)) -> u32 {
    dimension.0 * dimension.1
}
