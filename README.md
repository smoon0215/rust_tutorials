# Rust Tutorial

This project is a collection of small Rust programs designed to demonstrate core language features commonly used in embedded and application development.  
Each folder contains an individual program that focuses on a specific Rust concept, such as variables, loops, functions, data structures, and pattern matching.  

The project also includes a stretch challenge demonstrating the use of Rust’s `struct`, `enum`, and `Option`/`Result` features.

---

## Instructions for Build and Use

### Build Steps
1. Open a terminal in the `rust_tutorial` folder.
2. Run `cargo build` to verify all subprojects compile successfully.
3. To run an individual example, navigate to its folder (e.g. `cd req_variables`) and run:
   ```bash
   cargo run
   ```

### Usage Steps
1. Each subfolder demonstrates a specific Rust feature:
   - `req_variables`: Mutable and immutable variables.
   - `req_loops`: `for` and `while` loops.
   - `req_functions`: Ownership and borrowing.
   - `req_vectors`: The `Vec` data structure.
   - `req_match`: Pattern matching with `match`.
   - `req_stretch`: A bonus feature using `struct`, `enum`, or `Result`.
2. Open the code in Visual Studio Code to explore syntax and function behavior.
3. Modify variables and logic to experiment with Rust’s ownership and type safety rules.

---

## Development Environment

To recreate the development environment, install the following:

* **Rust** (latest stable version) — [https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)
* **Cargo** (installed automatically with Rust)
* **Visual Studio Code** — [https://code.visualstudio.com/](https://code.visualstudio.com/)
* **rust-analyzer** extension for VS Code

Run the following command to confirm installation:
```bash
rustc --version
cargo --version
```

---

## Useful Websites to Learn More

I found these websites useful in developing this software:

* [Rust Official Site](https://www.rust-lang.org/)
* [Rust — Wikipedia](https://en.wikipedia.org/wiki/Rust_(programming_language))
* [Rust Tutorial — TutorialsPoint](https://www.tutorialspoint.com/rust/index.htm)
* [The Rust Programming Language Book](https://doc.rust-lang.org/book/)

---

## Future Work

The following items I plan to fix, improve, and/or add to this project in the future:

* [ ] Add examples for traits and generics
* [ ] Demonstrate thread usage with `std::thread`
* [ ] Include embedded Rust examples using `no_std`
* [ ] Add unit tests for functions demonstrating `Result` and `Option`
