# Rust Basics Learning Repository

This repository is a beginner-friendly collection of small Rust examples covering the language fundamentals. Each example is stored as a separate executable so you can study and run one topic at a time.

## Prerequisites

- Install [Rust](https://www.rust-lang.org/tools/install), including `rustc`, `cargo`, and `rustup`
- A code editor or IDE, such as [Visual Studio Code](https://code.visualstudio.com/)
- Basic knowledge of programming concepts such as variables, functions, loops, and types

Check your Rust installation:

```bash
rustc --version
cargo --version
```

## Quick Start

Clone or download the repository, open a terminal in the project folder, and run any example:

```bash
cargo run --bin print
```

Replace `print` with the topic name you want to practice.

You can also compile all examples and run the main package:

```bash
cargo build
cargo run
```

## Learning Topics

| # | Topic | Example file | What you will learn | Command |
|---:|---|---|---|---|
| 1 | Printing and formatting | [`src/bin/print.rs`](src/bin/print.rs) | `print!`, `println!`, positional values, and named values | `cargo run --bin print` |
| 2 | Variables | [`src/bin/variables.rs`](src/bin/variables.rs) | Variable declarations, mutability, and variable scope | `cargo run --bin variables` |
| 3 | Data types | [`src/bin/datatypes.rs`](src/bin/datatypes.rs) | Scalar and compound types, type inference, and literals | `cargo run --bin datatypes` |
| 4 | Literals | [`src/bin/literals.rs`](src/bin/literals.rs) | Suffixed and unsuffixed numeric literals, type inference, and `size_of_val` | `cargo run --bin literals` |
| 5 | Type casting | [`src/bin/typecasting.rs`](src/bin/typecasting.rs) | Explicit conversions with `as`, `From`, `TryFrom`, and `TryInto` | `cargo run --bin typecasting` |
| 6 | Type aliasing | [`src/bin/aliasing.rs`](src/bin/aliasing.rs) | Defining type aliases with `type` and naming conventions | `cargo run --bin aliasing` |
| 7 | Functions | [`src/bin/function.rs`](src/bin/function.rs) | Defining functions, parameters, return values, and expressions | `cargo run --bin function` |
| 8 | Methods | [`src/bin/method.rs`](src/bin/method.rs) | Implementing methods with `impl` and calling them on values | `cargo run --bin method` |
| 9 | Ownership | [`src/bin/ownership.rs`](src/bin/ownership.rs) | Ownership, moves, copying, and heap data | `cargo run --bin ownership` |
| 10 | Borrowing and references | [`src/bin/borrow.rs`](src/bin/borrow.rs) | Immutable and mutable references and borrow rules | `cargo run --bin borrow` |
| 11 | Freezing | [`src/bin/freezing.rs`](src/bin/freezing.rs) | Temporary immutability while shared references (`&T`) are active | `cargo run --bin freezing` |
| 12 | Slices | [`src/bin/slice.rs`](src/bin/slice.rs) | Borrowing sections of strings and arrays without copying | `cargo run --bin slice` |
| 13 | Vectors | [`src/bin/vector.rs`](src/bin/vector.rs) | Creating, modifying, iterating, and indexing vectors | `cargo run --bin vector` |
| 14 | Conditional loops | [`src/bin/conditional_loop.rs`](src/bin/conditional_loop.rs) | `if`, `while`, `loop`, `for`, and ranges | `cargo run --bin conditional_loop` |
| 15 | Match expressions | [`src/bin/match.rs`](src/bin/match.rs) | Pattern matching, alternatives, guards, and `_` | `cargo run --bin match` |
| 16 | `if let` and `else` | [`src/bin/if_let_else.rs`](src/bin/if_let_else.rs) | Concise control flow for matching one pattern | `cargo run --bin if_let_else` |
| 17 | Structs | [`src/bin/struct.rs`](src/bin/struct.rs) | Named structs, field access, and struct updates | `cargo run --bin struct` |
| 18 | Enums | [`src/bin/enums.rs`](src/bin/enums.rs) | Enum variants, associated values, and `Option` | `cargo run --bin enums` |
| 19 | Error handling | [`src/bin/error_handling.rs`](src/bin/error_handling.rs) | Recoverable and unrecoverable errors, `Result`, and `?` | `cargo run --bin error_handling` |

## Recommended Learning Path

Follow the topics in this order if you are learning Rust from the beginning:

1. Start with printing and formatting.
2. Learn variables, data types, literals, type casting, and type aliasing.
3. Practice functions and methods.
4. Study ownership, borrowing, freezing, and slices.
5. Explore vectors and loops.
6. Learn `match`, `if let`, structs, and enums.
7. Finish with error handling.

For each topic:

1. Open the example file and read the comments.
2. Run the example with the listed command.
3. Change one line at a time and observe the result.
4. Add your own examples to the file.
5. Rebuild the project to confirm that your code compiles.

## Project Structure

```text
src/
├── main.rs
└── bin/
    ├── print.rs
    ├── variables.rs
    ├── datatypes.rs
    └── ...
```

## Useful Cargo Commands

```bash
cargo new project_name   # Create a new Rust project
cargo run                # Compile and run src/main.rs
cargo run --bin topic    # Compile and run a file in src/bin
cargo build              # Build the project
cargo check              # Check for errors without producing a full build
cargo test               # Run tests
cargo fmt                # Format Rust source files
cargo clippy             # Run Rust lints
```
