pub fn run() {
    let maybe_count: Option<u32> = Some(5);

    if let Some(count) = maybe_count {
        println!("Count is: {count}");
    } else {
        println!("No count");
    }
}
