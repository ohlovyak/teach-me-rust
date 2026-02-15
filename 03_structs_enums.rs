// ============================================
// STRUCTS AND ENUMS - Building Custom Types
// ============================================

fn main() {
    println!("=== Structs ===\n");
    
    // ===== STRUCTS =====
    // Structs are custom data types that group related data
    
    // Create an instance of a struct
    let user1 = User {
        username: String::from("alice"),
        email: String::from("alice@example.com"),
        sign_in_count: 1,
        active: true,
    };
    
    println!("User: {} ({})", user1.username, user1.email);
    
    // Structs are immutable by default
    let mut user2 = User {
        username: String::from("bob"),
        email: String::from("bob@example.com"),
        sign_in_count: 1,
        active: true,
    };
    user2.sign_in_count = 2;  // Can modify because user2 is mutable
    println!("User2 sign-in count: {}", user2.sign_in_count);
    
    // Struct update syntax
    let user3 = User {
        username: String::from("charlie"),
        email: String::from("charlie@example.com"),
        ..user1  // Copy remaining fields from user1
    };
    println!("User3: {} ({})", user3.username, user3.email);
    
    // Tuple structs (structs without named fields)
    let point = Point(0, 0, 0);
    println!("Point: ({}, {}, {})", point.0, point.1, point.2);
    
    // Unit-like structs (no fields)
    let _always_equal = AlwaysEqual;
    
    // Methods on structs
    let rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("\nRectangle area: {}", rect.area());
    println!("Can hold smaller? {}", rect.can_hold(&Rectangle { width: 20, height: 40 }));
    
    // Associated functions (like constructors)
    let square = Rectangle::square(10);
    println!("Square area: {}", square.area());
    
    println!("\n=== Enums ===\n");
    
    // ===== ENUMS =====
    // Enums let you define a type by enumerating its possible variants
    
    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));
    
    println!("Home IP: {:?}", home);
    println!("Loopback IP: {:?}", loopback);
    
    // Option enum (built-in, very important!)
    let some_number = Some(5);
    let some_string = Some("a string");
    let absent_number: Option<i32> = None;  // Must specify type for None
    
    println!("Some number: {:?}", some_number);
    println!("Absent number: {:?}", absent_number);
    
    // ===== PATTERN MATCHING =====
    // match is exhaustive - must handle all cases
    let coin = Coin::Quarter(UsState::Alaska);
    let value = value_in_cents(&coin);
    println!("Coin value: {} cents", value);
    
    // Matching with Option
    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("plus_one(Some(5)) = {:?}", six);
    println!("plus_one(None) = {:?}", none);
    
    // if let syntax (shorthand for match with one pattern)
    let some_value = Some(3);
    if let Some(3) = some_value {
        println!("Found three!");
    }
    
    // match with catch-all
    let dice_roll = 9;
    match dice_roll {
        3 => println!("Add fancy hat"),
        7 => println!("Remove fancy hat"),
        other => println!("Move {} spaces", other),  // Catch-all
    }
}

// ===== STRUCT DEFINITIONS =====

// Regular struct
struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}

// Tuple struct
struct Point(i32, i32, i32);

// Unit-like struct
struct AlwaysEqual;

// Struct with methods
struct Rectangle {
    width: u32,
    height: u32,
}

// Implementation block for Rectangle
impl Rectangle {
    // Method (takes &self)
    fn area(&self) -> u32 {
        self.width * self.height
    }
    
    // Method with another parameter
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
    
    // Associated function (doesn't take self - like a constructor)
    fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

// ===== ENUM DEFINITIONS =====

// Enum with variants that have data
#[derive(Debug)]  // Allows printing with {:?}
enum IpAddr {
    V4(u8, u8, u8, u8),
    V6(String),
}

// Enum with different types of data
enum Message {
    Quit,  // No data
    Move { x: i32, y: i32 },  // Named fields like a struct
    Write(String),  // Single String
    ChangeColor(i32, i32, i32),  // Three i32 values
}

// Coin enum for pattern matching example
#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    // ... etc
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: &Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}

// Pattern matching with Option
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}
