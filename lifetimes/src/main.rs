fn main() {
    let s1: String = String::from("Piyush"); // lifetime 'b
    let result: &str;

    {
        let s2: String = String::from("Piyush Garg"); // lifetime 'a
        result = longest(&s1, &s2);
    }

    println!("Longest String is {result}");
}

fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    x
}