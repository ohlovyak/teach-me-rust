// ============================================
// MODULES - Organizing Code
// ============================================
// This file demonstrates modules, but for a real project, use Cargo!

// ===== MODULE BASICS =====
// Modules help organize code and control privacy

mod front_of_house {
    // Public module
    pub mod hosting {
        // Public function
        pub fn add_to_waitlist() {
            println!("Adding to waitlist");
        }
        
        // Private function (can't be called from outside)
        fn seat_at_table() {
            println!("Seating at table");
        }
    }
    
    mod serving {
        fn take_order() {
            println!("Taking order");
        }
        
        fn serve_order() {
            println!("Serving order");
        }
        
        fn take_payment() {
            println!("Taking payment");
        }
    }
}

// Using modules
use crate::front_of_house::hosting;

fn main() {
    println!("=== Modules ===\n");
    
    // Call public function from module
    hosting::add_to_waitlist();
    
    // Absolute path
    crate::front_of_house::hosting::add_to_waitlist();
    
    // Relative path
    front_of_house::hosting::add_to_waitlist();
    
    // Using the 'use' keyword
    hosting::add_to_waitlist();
    
    // ===== STRUCTS AND ENUMS IN MODULES =====
    let mut meal = restaurant::Breakfast::summer("Rye");
    meal.toast = String::from("Wheat");
    println!("Toast: {}", meal.toast);
    
    // Public enum variants are all public
    let order1 = restaurant::Appetizer::Soup;
    let order2 = restaurant::Appetizer::Salad;
    
    // ===== NESTED PATHS =====
    use std::collections::HashMap;
    let mut map = HashMap::new();
    map.insert(1, 2);
    
    // Or use nested paths
    use std::{cmp::Ordering, io};
    use std::io::{self, Write};  // 'self' brings io into scope too
    
    // ===== RE-EXPORTING =====
    // pub use makes items available to external code
    // pub use crate::front_of_house::hosting;
}

// Another module example
mod restaurant {
    pub struct Breakfast {
        pub toast: String,  // Public field
        seasonal_fruit: String,  // Private field
    }
    
    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }
    
    // All variants of a public enum are public
    pub enum Appetizer {
        Soup,
        Salad,
    }
}

// ===== ORGANIZING INTO FILES =====
// In a real project with Cargo:
// 
// src/
//   lib.rs          (or main.rs)
//   front_of_house.rs
//   front_of_house/
//     hosting.rs
//     serving.rs
//
// In lib.rs:
// mod front_of_house;
//
// In front_of_house.rs:
// pub mod hosting;
// mod serving;
//
// In front_of_house/hosting.rs:
// pub fn add_to_waitlist() {}
