use std::sync::mpsc; // mpsc = Multiple Producer, Single Consumer
use std::thread;

pub fn run() {
    // 1. Channel banao: tx = transmitter (sender), rx = receiver
    let (tx, rx) = mpsc::channel();

    // 2. Spawned thread ko tx ki ownership dekar message bhejo
    thread::spawn(move || {
        let val = String::from("hi from spawned thread");
        tx.send(val).unwrap();
        // Note: `val` move ho chuka hai, yahan dobara use nahi kar sakte
    });

    // 3. Main thread par receiver se message receive karo
    // `recv()` tab tak block karega jab tak message na aa jaye
    let received = rx.recv().unwrap();
    println!("Got: {received}");
}
