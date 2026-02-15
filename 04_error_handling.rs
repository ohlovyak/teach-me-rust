// ============================================
// ERROR HANDLING - Result and Option
// ============================================
// Rust doesn't have exceptions. Instead, it uses Result<T, E> and Option<T>
// This makes error handling explicit and forces you to handle errors.

use std::fs::File;
use std::io::ErrorKind;

fn main() {
    println!("=== Option<T> ===\n");
    
    // ===== OPTION<T> =====
    // Option represents a value that might or might not exist
    // Option<T> = Some(T) | None
    
    let some_number = Some(5);
    let some_string = Some("hello");
    let absent_number: Option<i32> = None;
    
    // Unwrapping (dangerous - panics if None)
    // let x = absent_number.unwrap();  // PANIC!
    
    // Safe unwrapping with default
    let x = absent_number.unwrap_or(0);
    println!("Unwrapped with default: {}", x);
    
    // Pattern matching with Option
    match some_number {
        Some(value) => println!("Got value: {}", value),
        None => println!("No value"),
    }
    
    // if let syntax
    if let Some(value) = some_number {
        println!("Value is: {}", value);
    }
    
    // Using Option with functions
    let numbers = vec![1, 2, 3, 4, 5];
    let first = numbers.get(0);
    let tenth = numbers.get(10);
    
    match first {
        Some(n) => println!("First number: {}", n),
        None => println!("No first number"),
    }
    
    match tenth {
        Some(n) => println!("Tenth number: {}", n),
        None => println!("No tenth number (out of bounds)"),
    }
    
    println!("\n=== Result<T, E> ===\n");
    
    // ===== RESULT<T, E> =====
    // Result represents success (Ok) or failure (Err)
    // Result<T, E> = Ok(T) | Err(E)
    
    // Example: File operations return Result
    let file_result = File::open("hello.txt");
    
    match file_result {
        Ok(file) => println!("File opened successfully"),
        Err(error) => match error.kind() {
            ErrorKind::NotFound => println!("File not found"),
            ErrorKind::PermissionDenied => println!("Permission denied"),
            other_error => println!("Problem opening file: {:?}", other_error),
        },
    }
    
    // Using unwrap (panics on error)
    // let file = File::open("hello.txt").unwrap();
    
    // Using expect (panics with custom message)
    // let file = File::open("hello.txt").expect("Failed to open hello.txt");
    
    // Using unwrap_or_else for custom error handling
    let file = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating file: {:?}", error);
            })
        } else {
            panic!("Problem opening file: {:?}", error);
        }
    });
    println!("File handle: {:?}", file);
    
    println!("\n=== Propagating Errors ===\n");
    
    // Functions that can fail should return Result
    match read_username_from_file() {
        Ok(username) => println!("Username: {}", username),
        Err(e) => println!("Error: {:?}", e),
    }
    
    // Using ? operator (shorthand for propagating errors)
    match read_username_short() {
        Ok(username) => println!("Username (short): {}", username),
        Err(e) => println!("Error: {:?}", e),
    }
    
    println!("\n=== Custom Error Types ===\n");
    
    // Creating custom Result types
    match divide(10, 2) {
        Ok(result) => println!("10 / 2 = {}", result),
        Err(e) => println!("Error: {}", e),
    }
    
    match divide(10, 0) {
        Ok(result) => println!("Result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}

// Function that returns Result
fn read_username_from_file() -> Result<String, std::io::Error> {
    let f = File::open("username.txt");
    
    let mut f = match f {
        Ok(file) => file,
        Err(e) => return Err(e),  // Propagate error
    };
    
    // In real code, you'd read the file here
    // For now, just return an error
    Err(std::io::Error::new(
        std::io::ErrorKind::Other,
        "Could not read username",
    ))
}

// Same function using ? operator (much cleaner!)
fn read_username_short() -> Result<String, std::io::Error> {
    let _f = File::open("username.txt")?;  // ? returns early if error
    // If we got here, file opened successfully
    Err(std::io::Error::new(
        std::io::ErrorKind::Other,
        "Could not read username",
    ))
}

// Custom error handling example
fn divide(numerator: f64, denominator: f64) -> Result<f64, String> {
    if denominator == 0.0 {
        Err(String::from("Cannot divide by zero"))
    } else {
        Ok(numerator / denominator)
    }
}

// ===== BEST PRACTICES =====
// 1. Use Result for operations that can fail
// 2. Use Option for values that might not exist
// 3. Prefer match or ? operator over unwrap() in production code
// 4. Use unwrap() or expect() only in tests or when you're certain it won't fail
