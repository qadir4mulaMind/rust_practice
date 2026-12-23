fn main() {
    let s1 = String::from("Hello");
    println!("{}", size(&s1))
}

fn size(s: &String) -> usize{
    s.len()
}
