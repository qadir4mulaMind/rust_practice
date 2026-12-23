
fn main() {
    let y = true;
    let x = if  y {10} else {20};

    println!("{}", x);

    let mut a = 0;

    loop {
        println!("Hello buddy!");

        if a == 5{
            continue;
        }
        
        if a == 10{
            break;
        }
        a = a + 1;
    } 

    println!("End of loop.");
}
