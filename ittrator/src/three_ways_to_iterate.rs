pub fn run() {
    let v1 = vec![1, 2, 3, 4];

    for val in v1 {
        println!("{}", val);
    }

    println!();

    let v1 = vec![1, 2, 3, 4];

    let it = v1.into_iter(); // =>  val in v1 both are same are take ownership 

    for x in it {
        println!("{}", x);
    }

    println!();

    let v1 = vec![1, 2, 3, 4];

    for val in v1.iter() { // ye boorow krege that means &a hoga 
        println!("{val}");
    }
}
