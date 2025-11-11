# ☀️ Sol (Seif's Own Language)

> An experimental, statically-typed, interpreted language in Rust. PHP-inspired. Intentionally unstable and slow.

---

## What is Sol?

Sol is a programming language written from scratch in Rust. It is **statically typed** but **interpreted**, drawing high-level inspiration from the syntax and feel of PHP.

This project serves as a personal playground and experiment. Its primary purpose is to explore different concepts in language design, type systems, and syntax.

## ⚠️ Core Philosophy & Warning

This language is created with a very specific set of **anti-goals**.

- **Performance is Not a Goal:** Sol is intentionally slow. No effort is made to optimize its execution speed. It is a tool for thought, not for production workloads.
- **Stability is Not a Goal:** Sol is intentionally unstable. The syntax, type system, and core features can (and will) change dramatically and without warning.
- **This is a Side Project:** It is an experiment, not a product.

**Use at your own risk.** Do not build anything important with this.

## Building from Source

Since Sol is written in Rust, you can build it using Cargo:

1.  Clone the repository:

    ```sh
    git clone [https://github.com/azjezz/sol.git](https://github.com/azjezz/sol.git)
    cd sol
    ```

2.  Build the project:

    ```sh
    cargo build
    ```

3.  Run the interpreter (example):
    ```sh
    cargo run -- run examples/01-hello-fib.sol
    ```

## License

Sol is dual-licensed under your choice of the following:

- MIT License ([LICENSE-MIT](./LICENSE-MIT))
- Apache License, Version 2.0 ([LICENSE-APACHE](./LICENSE-APACHE))
