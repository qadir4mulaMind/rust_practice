fn main() {
    let a = [1, 2, 3, 4, 5, 6, 7];

    for i in a{
        println!("{i}");
    }

    println!();

    for x in 1..10{
        println!("{x}");
    }

    println!();

    for i in  (1..=8).rev(){
        println!("{i}");
    }
}