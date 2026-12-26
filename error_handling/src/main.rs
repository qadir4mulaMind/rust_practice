use std::fs::File;

fn main(){
    let file1 = File::open("hello.txt");

    let res = match file1 {
        Ok(file) => file,
        Err(error) => panic!("Problem opening the file: {error:?}"),
    };
}