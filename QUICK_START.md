# Quick Start Guide

## Installation

If you don't have Rust installed yet:

```bash
# Install Rust (includes rustc, cargo, and rustup)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Or visit https://rustup.rs/
```

After installation, restart your terminal or run:
```bash
source $HOME/.cargo/env
```

## Running the Examples

### Method 1: Direct Compilation (Simple Examples)

```bash
# Compile and run a single file
rustc 01_basics.rs && ./01_basics

# On Windows:
rustc 01_basics.rs && 01_basics.exe
```

### Method 2: Using Cargo (Recommended for Real Projects)

```bash
# Create a new project
cargo new my_project
cd my_project

# Run the project
cargo run

# Build without running
cargo build

# Build optimized version
cargo build --release
```

## Learning Path

1. **Start Here**: `01_basics.rs` - Learn variables, types, functions, and control flow
2. **Critical**: `02_ownership.rs` - Understand Rust's unique ownership system
3. **Data Structures**: `03_structs_enums.rs` - Build custom types
4. **Error Handling**: `04_error_handling.rs` - Learn Result and Option
5. **Collections**: `05_collections.rs` - Vectors, strings, hash maps
6. **Organization**: `06_modules.rs` - Organize your code
7. **Advanced**: `07_traits.rs` - Traits and generics
8. **Concurrency**: `08_concurrency.rs` - Threads and channels

## Tips for Learning

1. **Read the Comments**: Each file has extensive comments explaining concepts
2. **Experiment**: Try modifying the code to see what happens
3. **Compile Often**: Rust's compiler is your friend - it catches errors early!
4. **Don't Skip Ownership**: It's Rust's most unique feature and key to understanding the language
5. **Practice**: After each lesson, try writing a small program using those concepts

## Common Commands

```bash
# Check Rust version
rustc --version
cargo --version

# Format code
cargo fmt

# Check for errors without compiling
cargo check

# Run tests
cargo test

# View documentation
cargo doc --open
```

## Next Steps

After completing these examples:
- Read "The Rust Programming Language" book (free online)
- Try building a small project (CLI tool, web server, etc.)
- Explore the Rust ecosystem (crates.io)
- Join the Rust community (Discord, Reddit r/rust, etc.)

Happy learning! 🦀
