# Practice Projects

After going through the examples, try building these projects to reinforce your learning!

## Beginner Projects

### 1. Command-Line Calculator
Build a simple calculator that takes two numbers and an operation (+, -, *, /) as command-line arguments.

**Concepts to use:**
- Variables and types
- Functions
- Pattern matching (match)
- Error handling (Result, Option)
- Command-line arguments (`std::env::args()`)

### 2. Todo List
Create a simple todo list that can:
- Add items
- List all items
- Mark items as done
- Remove items

**Concepts to use:**
- Vectors
- Structs
- Enums
- Methods
- Ownership and borrowing

### 3. Guessing Game
Implement the classic guessing game where the program picks a random number and the user tries to guess it.

**Concepts to use:**
- Random numbers (`rand` crate)
- Loops
- Pattern matching
- User input (`std::io`)

## Intermediate Projects

### 4. Text Analyzer
Build a program that analyzes a text file and reports:
- Word count
- Character count
- Most common words
- Average word length

**Concepts to use:**
- File I/O
- Hash maps
- String manipulation
- Iterators

### 5. Simple HTTP Server
Create a basic HTTP server that responds to GET requests.

**Concepts to use:**
- External crates (`tokio`, `hyper`, or `actix-web`)
- Async/await (advanced)
- Error handling
- Structs and traits

### 6. Database-like Store
Build a simple key-value store that can:
- Store key-value pairs
- Retrieve values by key
- Save/load from a file
- Handle concurrent access

**Concepts to use:**
- Hash maps
- File I/O
- Serialization (`serde` crate)
- Mutex for thread safety

## Advanced Projects

### 7. Mini Database
Create a simple SQL-like database with:
- Tables
- INSERT, SELECT, UPDATE, DELETE operations
- Indexes
- Transactions

**Concepts to use:**
- Complex data structures
- Error handling
- File I/O
- Parsing

### 8. Web Scraper
Build a program that:
- Fetches web pages
- Parses HTML
- Extracts specific information
- Saves results to a file

**Concepts to use:**
- External crates (`reqwest`, `scraper`)
- Async programming
- Error handling
- Pattern matching

## Tips for Building Projects

1. **Start Small**: Begin with the simplest version, then add features
2. **Use Cargo**: Create projects with `cargo new project_name`
3. **Read Documentation**: Use `cargo doc --open` to explore standard library
4. **Search Crates**: Visit crates.io for useful libraries
5. **Compile Often**: Rust's compiler will guide you
6. **Don't Give Up**: Ownership errors are normal at first - you'll get it!

## Resources

- **The Rust Book**: https://doc.rust-lang.org/book/
- **Rust by Example**: https://doc.rust-lang.org/rust-by-example/
- **Crates.io**: https://crates.io/
- **Rustlings**: https://github.com/rust-lang/rustlings (interactive exercises)

Good luck! 🦀
