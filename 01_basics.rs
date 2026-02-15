// ============================================
// RUST BASICS - Variables, Types, Functions
// ============================================

fn main() {
    println!("Hello, Rust! 🦀");
    
    // ===== VARIABLES =====
    // Variables are immutable by default in Rust
    let x = 5;
    println!("x = {}", x);
    
    // To make a variable mutable, use 'mut'
    let mut y = 10;
    y = 20;  // This works because y is mutable
    println!("y = {}", y);
    
    // ===== TYPES =====
    // Rust has strong, static typing
    let integer: i32 = 42;           // 32-bit signed integer
    let float: f64 = 3.14;           // 64-bit floating point
    let boolean: bool = true;        // Boolean
    let character: char = '🦀';      // Unicode character (4 bytes)
    let string: &str = "Hello";      // String slice (immutable)
    
    println!("integer: {}, float: {}, boolean: {}, char: {}, string: {}", 
             integer, float, boolean, character, string);
    
    // ===== TYPE INFERENCE =====
    // Rust can often infer types
    let inferred = 42;  // Rust infers this is i32
    let inferred_float = 3.14;  // Rust infers this is f64
    
    // ===== CONSTANTS =====
    // Constants must have explicit type and cannot be mutable
    const MAX_POINTS: u32 = 100_000;  // Underscores for readability
    println!("Max points: {}", MAX_POINTS);
    
    // ===== SHADOWING =====
    // You can shadow variables (declare a new variable with the same name)
    let spaces = "   ";
    let spaces = spaces.len();  // spaces is now a number, not a string!
    println!("Number of spaces: {}", spaces);
    
    // ===== FUNCTIONS =====
    let sum = add(5, 3);
    println!("5 + 3 = {}", sum);
    
    // Function with no return value
    greet("Alice");
    
    // Function with multiple statements
    let result = multiply(4, 5);
    println!("4 * 5 = {}", result);
    
    // ===== CONTROL FLOW =====
    // If expressions (not statements - they return values!)
    let number = 7;
    let description = if number < 5 {
        "small"
    } else if number < 10 {
        "medium"
    } else {
        "large"
    };
    println!("{} is a {} number", number, description);
    
    // Loops
    println!("\n=== Loops ===");
    
    // Infinite loop (can be broken with 'break')
    let mut counter = 0;
    loop {
        counter += 1;
        if counter > 3 {
            break;
        }
        println!("Loop iteration: {}", counter);
    }
    
    // While loop
    let mut countdown = 3;
    while countdown > 0 {
        println!("Countdown: {}", countdown);
        countdown -= 1;
    }
    println!("Blast off! 🚀");
    
    // For loop (most common)
    let arr = [10, 20, 30, 40, 50];
    for element in arr.iter() {
        println!("Array element: {}", element);
    }
    
    // Range in for loop
    for i in 1..=5 {  // 1..=5 includes 5, 1..5 excludes 5
        println!("Number: {}", i);
    }
    
    // ===== ARRAYS =====
    // Fixed-size arrays
    let arr: [i32; 5] = [1, 2, 3, 4, 5];
    println!("\nFirst element: {}", arr[0]);
    println!("Array length: {}", arr.len());
    
    // Array with same value
    let zeros = [0; 5];  // [0, 0, 0, 0, 0]
    println!("Zeros array: {:?}", zeros);
}

// Function definition
// fn function_name(param1: type1, param2: type2) -> return_type
fn add(a: i32, b: i32) -> i32 {
    a + b  // No semicolon = return value (or use 'return a + b;')
}

// Function with no return value (returns unit type '()')
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

// Function with explicit return
fn multiply(a: i32, b: i32) -> i32 {
    let result = a * b;
    result  // Last expression is returned (no semicolon)
}
