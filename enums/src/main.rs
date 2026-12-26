#[derive(Debug)]
enum File {}

#[derive(Debug)]
struct Message {
    data: String,
    file: Option<File>,
}
fn main() {
    let msg = Message {
        data: String::from("Hello"),
        file: None, // File nahi hai, phir bhi valid hai
    };

    let op = Some(1);
    println!("{:?}", msg);

    println!("{:?}", op);
}
