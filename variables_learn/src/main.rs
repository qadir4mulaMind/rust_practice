fn main() {
    let age = 24; 
    println!("My age is: {age}");
    let mut age1 = 26;
    println!("My age is: {}", age1 + 10);

    const  UI: u8 = 3;
    println!("{}", UI);

    let(x, y): (u8, bool) = random_number().overflowing_add(56);
    println!("The value of x is: {}, and  value of y is :{}", x, y);

}

fn random_number() ->  u8{
    200
}