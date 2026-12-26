pub fn run() {
    let is_member = true;
    let fee = if is_member { 0 } else { 100 };

    println!("Fee: {fee}");
}
