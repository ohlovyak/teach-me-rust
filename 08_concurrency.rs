// ============================================
// CONCURRENCY - Threads and Channels
// ============================================
// Rust's ownership system prevents many concurrency bugs at compile time!

use std::thread;
use std::time::Duration;
use std::sync::{mpsc, Mutex, Arc};
use std::rc::Rc;

fn main() {
    println!("=== Threads ===\n");
    
    // ===== CREATING THREADS =====
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("hi number {} from the spawned thread!", i);
            thread::sleep(Duration::from_millis(1));
        }
    });
    
    for i in 1..5 {
        println!("hi number {} from the main thread!", i);
        thread::sleep(Duration::from_millis(1));
    }
    
    // Wait for thread to finish
    handle.join().unwrap();
    
    println!("\n=== Moving Data into Threads ===\n");
    
    // Using 'move' to take ownership
    let v = vec![1, 2, 3];
    
    let handle = thread::spawn(move || {
        println!("Here's a vector: {:?}", v);
    });
    
    // v is no longer valid here - it was moved into the thread
    // println!("{:?}", v);  // ERROR!
    
    handle.join().unwrap();
    
    println!("\n=== Channels ===\n");
    
    // ===== CHANNELS =====
    // Channels allow threads to communicate
    
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        let val = String::from("hi");
        tx.send(val).unwrap();
        // val is moved, can't use it here
    });
    
    let received = rx.recv().unwrap();
    println!("Got: {}", received);
    
    // Sending multiple values
    let (tx, rx) = mpsc::channel();
    
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("the"),
            String::from("thread"),
        ];
        
        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_secs(1));
        }
    });
    
    for received in rx {
        println!("Got: {}", received);
    }
    
    // Multiple producers
    let (tx, rx) = mpsc::channel();
    let tx1 = tx.clone();  // Clone the transmitter
    
    thread::spawn(move || {
        let vals = vec![
            String::from("hi"),
            String::from("from"),
            String::from("thread"),
            String::from("1"),
        ];
        
        for val in vals {
            tx1.send(val).unwrap();
            thread::sleep(Duration::from_millis(200));
        }
    });
    
    thread::spawn(move || {
        let vals = vec![
            String::from("more"),
            String::from("messages"),
            String::from("from"),
            String::from("thread"),
            String::from("2"),
        ];
        
        for val in vals {
            tx.send(val).unwrap();
            thread::sleep(Duration::from_millis(200));
        }
    });
    
    println!("\nMessages from multiple producers:");
    for received in rx {
        println!("Got: {}", received);
    }
    
    println!("\n=== Shared State Concurrency ===\n");
    
    // ===== MUTEX (Mutual Exclusion) =====
    // Mutex allows only one thread to access data at a time
    
    let m = Mutex::new(5);
    
    {
        let mut num = m.lock().unwrap();
        *num = 6;
    }
    
    println!("m = {:?}", m);
    
    // Sharing Mutex between threads
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    
    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }
    
    for handle in handles {
        handle.join().unwrap();
    }
    
    println!("Result: {}", *counter.lock().unwrap());
    
    println!("\n=== Key Concepts ===\n");
    println!("1. Threads: Use thread::spawn() to create threads");
    println!("2. Channels: Use mpsc::channel() for message passing");
    println!("3. Mutex: Use Mutex<T> for shared state");
    println!("4. Arc: Use Arc<T> (Atomically Reference Counted) to share data between threads");
    println!("5. Rc vs Arc: Rc is single-threaded, Arc is multi-threaded");
}

// ===== NOTES =====
// 
// Rust's ownership system prevents:
// - Data races (multiple threads accessing same data unsafely)
// - Race conditions (undefined behavior from timing)
//
// Common patterns:
// 1. Message passing (channels) - preferred in Rust
// 2. Shared state (Mutex) - when needed, but use carefully
//
// Best practices:
// - Prefer message passing over shared state
// - Use Arc<Mutex<T>> for shared mutable state
// - Always handle lock() results (they return Result)
