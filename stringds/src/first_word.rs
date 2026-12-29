pub fn run() {
    let mut name = String::from("Hello World");
    let ans = first_word(&name);

    println!("Ans is: {}", ans);
}

fn first_word(str: &String) -> &str {
    let mut space_index = 0;

    for i in str.chars() {
        if i == ' ' {
            break;
        }
        space_index += 1;
    }
    &str[0..space_index]
}
