// ============================================
// OWNERSHIP - Rust's Unique Memory Safety Feature
// ============================================
// Ownership is Rust's way of managing memory without a garbage collector.
// It prevents common bugs like use-after-free, double-free, and memory leaks.

fn main() {
    println!("=== Ownership Basics ===\n");
    
    // ===== OWNERSHIP RULES =====
    // 1. Each value has a variable that's its "owner"
    // 2. Only one owner at a time
    // 3. When the owner goes out of scope, the value is dropped
    
    // Simple values (stored on the stack) are copied
    let x = 5;
    let y = x;  // x is copied to y (both are valid)
    println!("x = {}, y = {}", x, y);  // Both work!
    
    // Strings (stored on the heap) are moved
    let s1 = String::from("hello");
    let s2 = s1;  // s1 is MOVED to s2 (s1 is no longer valid!)
    // println!("{}", s1);  // ERROR! s1 is no longer valid
    println!("s2 = {}", s2);  // This works
    
    // ===== CLONING =====
    // If you want to copy heap data, use clone()
    let s3 = String::from("world");
    let s4 = s3.clone();  // Deep copy (both are valid)
    println!("s3 = {}, s4 = {}", s3, s4);
    
    // ===== BORROWING (REFERENCES) =====
    // Instead of moving, you can borrow with &
    let s5 = String::from("borrowed");
    let len = calculate_length(&s5);  // Pass a reference
    println!("The length of '{}' is {}.", s5, len);  // s5 is still valid!
    
    // ===== MUTABLE REFERENCES =====
    let mut s6 = String::from("hello");
    change_string(&mut s6);  // Mutable reference
    println!("Changed string: {}", s6);
    
    // ===== BORROWING RULES =====
    // 1. You can have either:
    //    - One mutable reference, OR
    //    - Multiple immutable references
    // 2. References must always be valid
    
    let mut s7 = String::from("test");
    let r1 = &s7;      // OK: immutable reference
    let r2 = &s7;       // OK: another immutable reference
    println!("r1: {}, r2: {}", r1, r2);
    // r1 and r2 go out of scope here
    
    let r3 = &mut s7;  // OK: now we can have a mutable reference
    println!("r3: {}", r3);
    
    // ===== OWNERSHIP AND FUNCTIONS =====
    let s8 = String::from("function test");
    takes_ownership(s8);  // s8 is moved into the function
    // println!("{}", s8);  // ERROR! s8 is no longer valid
    
    let s9 = String::from("borrow test");
    borrows_reference(&s9);  // s9 is borrowed, not moved
    println!("s9 is still valid: {}", s9);  // This works!
    
    // ===== RETURNING OWNERSHIP =====
    let s10 = gives_ownership();  // Function gives ownership
    println!("Received: {}", s10);
    
    let s11 = String::from("hello");
    let s12 = takes_and_gives_back(s11);  // s11 is moved in, s12 gets ownership
    println!("Got back: {}", s12);
    
    // ===== SLICES =====
    // Slices let you reference a contiguous sequence of elements
    let s13 = String::from("hello world");
    let word = first_word(&s13);
    println!("First word: {}", word);
    
    // String slices are &str
    let s14 = "Hello, world!";  // This is a string slice
    let slice = &s14[0..5];      // Also a string slice
    println!("Slice: {}", slice);
}

// Function that takes ownership
fn takes_ownership(some_string: String) {
    println!("Took ownership of: {}", some_string);
}  // some_string goes out of scope and is dropped

// Function that borrows (takes a reference)
fn borrows_reference(some_string: &String) {
    println!("Borrowed: {}", some_string);
}  // some_string goes out of scope, but nothing is dropped

// Function that calculates length using a reference
fn calculate_length(s: &String) -> usize {
    s.len()
}  // s goes out of scope, but nothing is dropped

// Function that modifies a string using a mutable reference
fn change_string(some_string: &mut String) {
    some_string.push_str(", world!");
}

// Function that gives ownership
fn gives_ownership() -> String {
    let some_string = String::from("yours");
    some_string  // Ownership is moved out
}

// Function that takes and gives back ownership
fn takes_and_gives_back(a_string: String) -> String {
    a_string  // Ownership is moved out
}

// Function that returns a string slice
fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();
    
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }
    
    &s[..]  // Return the whole string if no space found
}
