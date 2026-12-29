//! Complete Rust Multithreading Examples (Single-File Reference)
//!
//! Covers:
//! 1. Spawning a thread & awaiting it with `join()` (matches the marathon slide).
//! 2. Moving ownership into a thread with the `move` keyword.
//! 3. Returning a value from a spawned thread.
//! 4. Message passing between threads using `std::sync::mpsc` channels.
//! 5. Safe shared mutable state across threads using `Arc<Mutex<T>>`.

use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

pub fn run() {
    println!("--- 1. Basic spawn + join (same flow as the slide) ---");
    basic_spawn_and_join();

    println!("\n--- 2. Moving owned data into a thread ---");
    move_closure_example();

    println!("\n--- 3. Returning a value from a thread ---");
    return_value_from_thread();

    println!("\n--- 4. Message passing with mpsc channels ---");
    channel_example();

    println!("\n--- 5. Shared mutable state with Arc<Mutex<T>> ---");
    arc_mutex_example();
}

/// Spawns a background thread, waits for it to finish via `join()`,
/// and only then runs the main thread's loop (mirrors the slide's
/// "Awaiting the thread to finish before running the iteration on the main thread").
fn basic_spawn_and_join() {
    // `thread::spawn` takes a closure and returns a `JoinHandle<()>`.
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {i} from the spawned thread!");
            // Yield briefly so interleaving is visible in terminal output.
            thread::sleep(Duration::from_millis(1));
        }
    });

    // Block the current (`main`) thread until `handle` completes.
    // If you move this below the next loop, both loops run concurrently.
    handle.join().expect("spawned thread panicked");

    for i in 1..5 {
        println!("hi number {i} from the main thread!");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Demonstrates `move` closures.
/// Because a spawned thread might outlive the current stack frame, Rust
/// requires transferring ownership of captured variables with `move`.
fn move_closure_example() {
    let message = String::from("hello from main");

    let handle = thread::spawn(move || {
        // `message` is now owned by this thread; using it in `main` after
        // `thread::spawn` would fail to compile.
        println!("Thread received: {message}");
    });

    handle.join().expect("move thread panicked");
}

/// Demonstrates collecting a computed result from a worker thread.
fn return_value_from_thread() {
    let handle = thread::spawn(|| {
        let mut sum = 0;
        for i in 1..=10 {
            sum += i;
        }
        sum // Returned as the `Ok(sum)` payload of `handle.join()`.
    });

    let total = handle.join().expect("sum thread panicked");
    println!("Sum 1..=10 computed on worker thread: {total}");
}

/// Demonstrates Multi-Producer, Single-Consumer (`mpsc`) channels.
/// Multiple sender clones (`tx.clone()`) can push values into one receiver (`rx`).
fn channel_example() {
    let (tx, rx) = mpsc::channel();

    // Spawn 3 producer threads, each sending its own message.
    for worker_id in 0..3 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            let msg = format!("task complete from worker {worker_id}");
            // `send` transfers ownership of `msg` into the channel.
            tx_clone.send(msg).expect("receiver was dropped");
        });
    }

    // Drop the original `tx` so `rx` knows no more messages will arrive
    // once all cloned senders finish.
    drop(tx);

    // Iterating `rx` blocks until a message arrives and stops when all senders drop.
    for received in rx {
        println!("Channel got: {received}");
    }
}

/// Demonstrates safe shared mutability across threads.
/// - `Mutex<T>` enforces exclusive access (only one thread locks at a time).
/// - `Arc<T>` (Atomic Reference Counting) shares ownership across threads safely.
fn arc_mutex_example() {
    let counter = Arc::new(Mutex::new(0_u32));
    let mut handles = Vec::new();

    for _ in 0..4 {
        // Clone the Arc pointer (cheap atomic refcount increment), not the Mutex.
        let counter_ref = Arc::clone(&counter);

        let handle = thread::spawn(move || {
            for _ in 0..25 {
                // Acquire lock; guard automatically unlocks when it goes out of scope.
                let mut num = counter_ref.lock().expect("mutex poisoned");
                *num += 1;
            }
        });

        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("counter thread panicked");
    }

    // Lock one final time on the main thread to read the final count (expected: 100).
    let final_count = *counter.lock().expect("mutex poisoned");
    println!("Final shared counter value: {final_count}");
}