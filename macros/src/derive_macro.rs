struct User {
    name: String,
    age: u32,
}

impl std::fmt::Debug for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "In Debug mode, Name: {}, Age: {}.", self.name, self.age)
    }
}

impl std::fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "In display mode, Name: {}, Age: {}.",
            self.name, self.age
        )
    }
}

pub fn driver() {
    let u = User {
        name: String::from("Qadir"),
        age: 18,
    };

    println!("{}", u);

    println!("{:?}", u);
}
