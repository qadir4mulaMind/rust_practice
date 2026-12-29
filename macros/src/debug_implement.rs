#[derive(Debug)]
struct User {
    name: String,
    age: u32,
    last_name: String,
    address: Address,
}
#[derive(Debug)]

struct Address {
    city: String,
    pincode: u32,
}

pub fn driver() {
    let u = User {
        name: String::from("Qadir"),
        age: 18,
        last_name: String::from("Qadir"),
        address: Address {
            city: String::from("Budhana"),
            pincode: 251309,
        },
    };

    println!("{:?}", u);
}
