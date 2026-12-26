use std::collections::{HashMap, hash_map};
fn main() {
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 8);
    scores.insert(String::from("green"), 15);

    println!("{:?}", scores);
    println!("{}", scores.get(&String::from("Blue")).unwrap_or(&0));

    for (key, value) in &scores{
        println!("{}: {}", key, value);
    }

    println!();

    scores.insert(String::from("Blue"), 111);

    for (key, value) in &scores{
        println!("{}: {}", key, value);
    }
}
