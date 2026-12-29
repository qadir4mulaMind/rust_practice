macro_rules! vector {
    ( $( $x:expr ),* ) => {
        {
            let mut temp_vec = Vec::new();
            $(
                temp_vec.push($x);
            )*
            temp_vec
        }
    };
}

pub fn driver() {
    let ans: Vec<i32> = vector!{1, 2, 3, 4};
    println!("{}", ans[0]);
}
