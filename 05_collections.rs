// ============================================
// COLLECTIONS - Vectors, Strings, Hash Maps
// ============================================

use std::collections::HashMap;

fn main() {
    println!("=== Vectors ===\n");
    
    // ===== VECTORS =====
    // Vectors are growable arrays stored on the heap
    
    // Create empty vector (type must be specified or inferred)
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    println!("Vector: {:?}", v);
    
    // Create vector with initial values (macro)
    let v2 = vec![1, 2, 3, 4, 5];
    println!("Vector 2: {:?}", v2);
    
    // Accessing elements
    let third = &v2[2];  // Panics if index out of bounds
    println!("Third element: {}", third);
    
    let third = v2.get(2);  // Returns Option<&T>
    match third {
        Some(value) => println!("Third element (safe): {}", value),
        None => println!("No third element"),
    }
    
    // Iterating over vectors
    println!("\nIterating over vector:");
    for i in &v2 {
        println!("{}", i);
    }
    
    // Iterating and modifying
    let mut v3 = vec![1, 2, 3];
    for i in &mut v3 {
        *i *= 2;  // Dereference to modify
    }
    println!("Doubled vector: {:?}", v3);
    
    // Vectors can store different types using enums
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }
    
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];
    println!("Mixed types: {:?}", row);
    
    println!("\n=== Strings ===\n");
    
    // ===== STRINGS =====
    // Rust has two string types:
    // - &str: string slice (immutable, fixed size)
    // - String: growable, mutable, owned string
    
    // Creating strings
    let s1 = String::new();
    let s2 = "initial contents".to_string();
    let s3 = String::from("initial contents");
    
    println!("s2: {}, s3: {}", s2, s3);
    
    // Updating strings
    let mut s = String::from("foo");
    s.push_str("bar");  // Push a string slice
    s.push('!');        // Push a single character
    println!("Updated string: {}", s);
    
    // Concatenation
    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    let s3 = s1 + &s2;  // s1 is moved, s2 is borrowed
    // println!("{}", s1);  // ERROR! s1 was moved
    println!("Concatenated: {}", s3);
    
    // Using format! macro (doesn't take ownership)
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    let s = format!("{}-{}-{}", s1, s2, s3);
    println!("Formatted: {}", s);
    println!("s1 still valid: {}", s1);  // s1 wasn't moved!
    
    // String indexing (Rust strings are UTF-8, so indexing is complex)
    let hello = "Здравствуйте";  // Russian text
    // let h = hello[0];  // ERROR! Can't index strings directly
    
    // Slicing strings (be careful with UTF-8!)
    let s = "hello";
    let slice = &s[0..2];  // "he"
    println!("String slice: {}", slice);
    
    // Iterating over strings
    println!("\nIterating over string characters:");
    for c in "नमस्ते".chars() {  // Hindi text
        println!("{}", c);
    }
    
    println!("\nIterating over string bytes:");
    for b in "hello".bytes() {
        println!("{}", b);
    }
    
    println!("\n=== Hash Maps ===\n");
    
    // ===== HASH MAPS =====
    // Hash maps store key-value pairs
    
    // Creating hash maps
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("Scores: {:?}", scores);
    
    // Accessing values
    let team_name = String::from("Blue");
    let score = scores.get(&team_name);
    match score {
        Some(s) => println!("Blue team score: {}", s),
        None => println!("Blue team not found"),
    }
    
    // Iterating over hash maps
    println!("\nAll scores:");
    for (key, value) in &scores {
        println!("{}: {}", key, value);
    }
    
    // Updating values
    scores.insert(String::from("Blue"), 25);  // Overwrites existing
    println!("Updated Blue score: {:?}", scores);
    
    // Only insert if key doesn't exist
    scores.entry(String::from("Yellow")).or_insert(50);
    scores.entry(String::from("Red")).or_insert(30);
    println!("Scores after entry: {:?}", scores);
    
    // Update based on old value
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    
    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;  // Dereference to modify
    }
    println!("Word counts: {:?}", map);
    
    // Hash maps take ownership of owned values
    let field_name = String::from("Favorite color");
    let field_value = String::from("Blue");
    
    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    // field_name and field_value are now invalid!
    // println!("{}", field_name);  // ERROR!
    
    // But references work fine (values must live as long as the map)
    let field_name = "Favorite color";
    let field_value = "Blue";
    let mut map = HashMap::new();
    map.insert(field_name, field_value);
    println!("{}: {}", field_name, field_value);  // Still valid!
}
