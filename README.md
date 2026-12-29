# Rust Practice 🦀

A hands-on repository documenting my journey of learning **Rust** through practical programs, focused experiments, exercises, and project-oriented exploration.

The goal is to understand not only Rust syntax, but also the concepts behind its design: ownership, borrowing, memory safety, type-driven modelling, error handling, abstraction, and safe concurrency.

This repository contains small experiments and independent Cargo projects, each focused on understanding a particular Rust concept.

## Learning Roadmap

### 1. Language Fundamentals
- Variables, mutability, constants, and data types
- Functions, expressions, and control flow
- Conditional statements and loops
- Pattern matching
- Input parsing and basic problem-solving

### 2. Data Structures & Types
- Structs, methods, and associated functions
- Enums and pattern matching
- Strings and string slices
- Vectors (`Vec<T>`)
- Hash maps (`HashMap<K, V>`)

### 3. Ownership, Borrowing & Lifetimes
- Ownership rules and move semantics
- Immutable and mutable references
- Borrowing and slices
- Lifetime annotations
- Lifetime-aware functions and generic bounds

### 4. Generics, Traits & Modules
- Generic functions and types
- Defining and implementing traits
- Trait method disambiguation
- Modules and nested modules
- Visibility and privacy
- Library and binary crate organisation

### 5. Error Handling & Iterators
- `Option<T>` and `Result<T, E>`
- Error propagation using `?`
- File I/O and error handling
- `iter()` and `into_iter()`
- Iterator adapters:
  - `filter()`
  - `map()`
  - Chaining iterator operations

### 6. Macros & Formatting
- Declarative macros using `macro_rules!`
- Deriving traits with `#[derive(Debug)]`
- Manual implementation of `Debug` and `Display`
- Serialization and deserialization experiments
- Custom vector macro implementation

### 7. Concurrency & Multithreading
- Creating threads using `thread::spawn()`
- Thread synchronisation using `join()`
- Ownership transfer using `move` closures
- Returning values from threads
- Message passing using `std::sync::mpsc`
- Multiple producers and a single consumer
- Shared state using `Arc<Mutex<T>>`

## Projects & Experiments

| Directory | Concepts Covered |
|---|---|
| `hello_cargo/` | Cargo setup and basic executable |
| `variables_learn/` | Variables and mutability |
| `conditional/` | Conditions, loops and pattern matching |
| `challenges/` | Fibonacci, temperature conversion and other exercises |
| `gessing_game/` | Interactive guessing game |
| `ownership/` | Ownership and move semantics |
| `stringds/` | Strings and slices |
| `vectords/` | Vector collections |
| `hash_map/` | Hash-map collections |
| `structs/` | Structs and methods |
| `enums/` | Enum types |
| `matches/` | Pattern matching |
| `genrics/` | Generic programming |
| `traits/` | Trait implementations and method disambiguation |
| `lifetimes/` | Lifetime parameters and generic bounds |
| `ittrator/` | Iterator operations and adapters |
| `error_handling/` | File I/O and error propagation |
| `garden_module/` | Module organisation |
| `restaurant/` | Modules, visibility and library structure |
| `my_lib/` | Library crate experiment |
| `my_project/` | Cargo project experiment |
| `auth_service/` | Modular authentication-flow and database-boundary experiment |
| `messagepassing/` | Inter-thread communication using MPSC channels |
| `multithread/` | Thread spawning, joining, channels and shared state |
| `macros/` | Declarative macros and formatting-trait experiments |

## Repository Structure

```text
rust_practice/
│
├── auth_service/
├── challenges/
├── conditional/
├── enums/
├── error_handling/
├── garden_module/
├── genrics/
├── gessing_game/
├── hash_map/
├── hello_cargo/
├── ittrator/
├── lifetimes/
├── macros/
├── matches/
├── messagepassing/
├── multithread/
├── my_lib/
├── my_project/
├── ownership/
├── restaurant/
├── stringds/
├── structs/
├── traits/
├── variables_learn/
├── vectords/
│
├── .gitignore
├── LICENSE
├── main.rs
└── README.md
```

*Note: Directory names reflect their current names in the repository.*

## Getting Started

### Prerequisites

Install Rust and Cargo using the official Rust installation instructions:

https://www.rust-lang.org/tools/install

Verify the installation:

```bash
rustc --version
cargo --version
```

### Running an Experiment

Most topic directories contain independent Cargo projects.

Navigate to the project directory:

```bash
cd hello_cargo
```

Run the project:

```bash
cargo run
```

Run tests where available:

```bash
cargo test
```

## Learning Philosophy

My approach to learning Rust:

- Understand concepts before memorising syntax.
- Build a strong mental model of how Rust works internally.
- Experiment with small programs.
- Learn from compiler errors rather than avoiding them.
- Understand ownership and borrowing deeply.
- Explore both implementation and underlying design decisions.
- Gradually move from fundamentals towards advanced systems programming.

## Technology Stack

- **Language:** Rust
- **Build System:** Cargo
- **Standard Library:** Rust `std`
- **Version Control:** Git & GitHub

---

**Learning Rust one concept at a time — building, experimenting, debugging, and understanding how things work under the hood.** 🦀