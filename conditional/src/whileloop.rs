pub fn run() {
    let mut v1: Vec<i32> = vec![1, 2, 3, 4];

    let mut v1_iter = v1.iter_mut();

    while let Some(val) = v1_iter.next() {
        println!("{}", val);
    }
}