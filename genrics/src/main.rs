struct User {
    email: String,
}

fn main() {
    let _user = vec![
        User {
            email: String::from("qadir@gmail.com"),
        },
        User {
            email: String::from("ali@gmail.com"),
        },
    ];

    let list1 = vec![1, 3, 2, 6, 0, 9, 66, 12, 21];
    println!("The largest number is: {}.", largest(&list1));

    let list2 = vec![1.2, 3.4, 5.1, 99.4, 2.0];
    println!("The largest number is: {}.", largest(&list2));
}

fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut ans = &list[0];
    for item in list {
        if item > ans {
            ans = item;
        }
    }
    ans
}
