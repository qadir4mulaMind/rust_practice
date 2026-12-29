use std::sync::mpsc;
use std::thread;

pub fn run() {
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone(); // Doosre thread ke liye transmitter ka clone

    thread::spawn(move || {
        let msgs = vec!["hi", "from", "thread 1"];
        for msg in msgs {
            tx.send(String::from(msg)).unwrap();
        }
    });

    thread::spawn(move || {
        let msgs = vec!["more", "from", "thread 2"];
        for msg in msgs {
            tx1.send(String::from(msg)).unwrap();
        }
    });

    // Dono transmitters drop hone par ye loop apne aap ruk jayega
    for received in rx {
        println!("Got: {received}");
    }
}