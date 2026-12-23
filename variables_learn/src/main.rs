fn main() {
    let y = true;
    let x = if y { 10 } else { 20 };

    println!("{}", x);

    let mut a = 0;

    let result = 'inner_loop: loop {
        println!("Hello buddy!");
        loop {
            if a == 20 {
                break 'inner_loop 40;
            }
            a = a + 1;
            break; 
        }
    };

    println!("{}", result);
    println!("End of loop.");
}