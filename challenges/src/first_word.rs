fn find_word(s: &str) -> usize {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return i;
        }
    }

    s.len()
}

pub fn run() {
    let index = find_word("Hello world");
    println!("Result: {}", index); // Prints 5
}