fn main() {
    let s1 = String::from("Hello"); // (upar scrolled part mein declared)
    let result;
    {
        let s2: String = String::from("Piyush Garg");
        result = longest(&s1, &s2);
    }

    println!("Longest String is {result}");
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        return x;
    }
    y
}