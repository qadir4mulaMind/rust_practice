use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let file1 = File::open("hello.txt");

    let _res = match file1 {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("problem in file creation: {e:?}"),
            },
            other_error => {
                panic!("problem in opening the file: {other_error:?}");
            }
        },
    };
}
