fn main() {
    let mut s1 = String::from("Hello");
    modif(&mut s1);

    println!("{s1}");
}

fn modif(s: &mut String){
    s.push_str("World");
}
