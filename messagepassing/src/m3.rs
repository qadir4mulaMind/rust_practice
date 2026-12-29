use std::{
    sync::mpsc,
    thread::spawn,
};

pub fn run() {
    let (tx, rx) = mpsc::channel();

    spawn(move || {
        tx.send(String::from("Hello World!")).unwrap();
    });

    let val = rx.recv();

    match val {
        Ok(x) => println!("{}", x),
        Err(err) => println!("Error during reading the data: {}", err),
    }
}