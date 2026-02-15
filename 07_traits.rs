// ============================================
// TRAITS - Defining Shared Behavior
// ============================================
// Traits are similar to interfaces in other languages
// They define functionality that a type must implement

use std::fmt::{Display, Debug};

fn main() {
    println!("=== Traits ===\n");
    
    // ===== BASIC TRAIT USAGE =====
    let tweet = Tweet {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        retweet: false,
    };
    
    println!("1 new tweet: {}", tweet.summarize());
    
    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Iceburgh"),
        content: String::from("The Pittsburgh Penguins once again are the best hockey team in the NHL."),
    };
    
    println!("New article available! {}", article.summarize());
    
    // ===== TRAIT BOUNDS =====
    // Functions can require types to implement certain traits
    notify(&tweet);
    notify(&article);
    
    // ===== GENERICS WITH TRAITS =====
    let number_list = vec![34, 50, 25, 100, 65];
    let result = largest(&number_list);
    println!("Largest number: {}", result);
    
    let char_list = vec!['y', 'm', 'a', 'q'];
    let result = largest(&char_list);
    println!("Largest char: {}", result);
    
    // ===== LIFETIME ANNOTATIONS =====
    // Lifetimes ensure references are valid
    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {}", result);
    }
    
    // ===== STATIC DISPATCH VS DYNAMIC DISPATCH =====
    // Static dispatch (monomorphization - compiler generates specific code)
    let tweet = Tweet {
        username: String::from("user"),
        content: String::from("content"),
        reply: false,
        retweet: false,
    };
    print_summary(&tweet);  // Compiler knows exact type
    
    // Dynamic dispatch (trait objects - runtime polymorphism)
    let tweet = Box::new(Tweet {
        username: String::from("user"),
        content: String::from("content"),
        reply: false,
        retweet: false,
    });
    print_summary_dyn(tweet);  // Uses trait object
}

// ===== DEFINING TRAITS =====

// Basic trait definition
pub trait Summary {
    fn summarize(&self) -> String;
    
    // Default implementation
    fn summarize_author(&self) -> String {
        String::from("(Read more...)")
    }
}

// ===== IMPLEMENTING TRAITS =====

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
    
    // Can override default implementation
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}

// ===== TRAIT BOUNDS =====

// Function that requires a type to implement Summary
pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}

// Alternative syntax with trait bounds
pub fn notify_alt<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// Multiple trait bounds (example - commented out since not used)
// fn some_function<T: Summary + Display, U: Clone + Debug>(t: &T, u: &U) -> i32 {
//     // ...
//     0
// }

// Using 'where' clause for cleaner syntax (example - commented out since not used)
// fn some_function_where<T, U>(t: &T, u: &U) -> i32
// where
//     T: Summary + Display,
//     U: Clone + Debug,
// {
//     // ...
//     0
// }

// ===== GENERICS =====

// Generic function with trait bounds
fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
    let mut largest = list[0];
    
    for &item in list {
        if item > largest {
            largest = item;
        }
    }
    
    largest
}

// Generic struct
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn new(x: T, y: T) -> Point<T> {
        Point { x, y }
    }
}

// Implementation for specific type
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

// ===== LIFETIMES =====

// Lifetime annotations ensure references are valid
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

// Lifetime in struct
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }
    
    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention! {}", announcement);
        self.part
    }
}

// ===== STATIC VS DYNAMIC DISPATCH =====

// Static dispatch (monomorphization)
fn print_summary<T: Summary>(item: &T) {
    println!("{}", item.summarize());
}

// Dynamic dispatch (trait objects)
fn print_summary_dyn(item: Box<dyn Summary>) {
    println!("{}", item.summarize());
}
