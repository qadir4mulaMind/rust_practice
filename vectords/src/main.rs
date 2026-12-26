fn main() {
    let mut vect = Vec::new();
    vect.push(1);
    vect.push(2);
    vect.push(3);
    vect.push(4);

    println!("{:?}", vect);

    let vec2 = vec![1, 2, 57, 66];

    println!("{:?}", vec2);

    let third_value = vec2[2];

    println!("value is: {}", third_value);

    println!("the value is {}", vec2.get(40).unwrap_or(&-1));

    let value = match vec2.get(40) {
        Some(value) => value,
        None => {
            println!("Index out of bound!");
            &-1
        }
    };

    println!("{value}");

    println!("Traversing to vector.");

    for i in &vec2 {
        println!("{i}");
    }

    let mut v3 = vec![1, 2, 3, 4, 5, 6];
    for i in &mut v3 {
        *i += 50;
    }

    println!("After mutating");

    for i in &v3 {
        println!("{i}");
    }
}
