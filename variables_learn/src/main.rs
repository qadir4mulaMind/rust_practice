fn main() {
    let age = 24; 
    println!("My age is: {age}");
    let mut age1 = 26;
    println!("My age is: {}", age1 + 10);

    const  UI: u8 = 3;
    println!("{}", UI);

    let x = random_number().wrapping_add(56);
    println!("The value is: {x}");

}

fn random_number() ->  u8{
    200
}