fn main() {
    let age = 24; 
    println!("My age is: {age}");
    let mut age1 = 26;
    println!("My age is: {}", age1 + 10);

    const  UI: u8 = 3;
    println!("{}", UI);

    let x = match random_number().checked_add(56){
        Some(num) => num, 
        None => {
            println!("Can not add!");
            return;
        }
    };

}

fn random_number() ->  u8{
    200
}