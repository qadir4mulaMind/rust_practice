fn main() {
    let list1 = vec![1, 3, 2, 6, 0, 9, 66, 12, 21];
    println!("Th largest number is: {}.", largest_number(&list1));
    let list2 = vec![1.2, 3.4, 5.1, 99.4, 2.0];
    println!("Th largest number is: {}.", largest_number1(&list2));
}

fn largest_number(list: &[i32]) -> &i32 {
    let mut res = &list[0];
    for item in list {
        if item > res {
            res = item
        }
    }
    res
}

fn largest_number1(list: &[f32]) -> &f32 {
    let mut res = &list[0];
    for item in list {
        if item > res {
            res = item
        }
    }
    res
}
