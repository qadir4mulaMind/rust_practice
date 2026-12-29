#[derive(Debug)]
struct User {
    name: String,
    age: u32,
}

pub fn driver() {
    let u = User {
        name: String::from("Qadir"),
        age: 18,
    };


    println!("{:?}", u);
}
