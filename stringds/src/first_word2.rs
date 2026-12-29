pub fn run() {
    let name = String::from("hello world");
    let ans = first_word(str: name);
    println!("ans is {}", ans); 
}

fn first_word(str: String) -> String {
    let mut ans = String::from("");
    for i in str.chars() {
        if i == ' ' {
            break;
        }
        ans.push_str(&i.to_string());
    }
    return ans;
}