# Day 1 — Start Safely

[Home](../README.md) · [Next: Day 2](day-02.md)

## Goals

- understand what Rust protects at compile time;
- create immutable and mutable variables;
- distinguish a few basic types;
- print values and write a function; and
- compile and run a small program.

## Warm-up: what Rust does for you

Rust is a systems programming language that aims to make fast, reliable
software. Its compiler checks many memory and concurrency mistakes before the
program runs. During your first week, that compiler may feel strict. Treat its
messages as a conversation: it tells you what Rust knows and offers a likely
fix.

Create a Cargo project later with:

```console
cargo new hello_rust
cd hello_rust
cargo run
```

Cargo creates `Cargo.toml` (project metadata) and `src/main.rs` (the main
program). `cargo run` compiles and starts the program. `cargo check` is a fast
way to ask Cargo whether the code can compile.

## Values and bindings

A `let` statement binds a value to a name:

```rust
let name = "Ada";
let lessons = 7;
```

Bindings are immutable by default. This helps you see where data can change.
Choose `mut` deliberately when a value must change:

```rust
let mut progress = 1;
progress += 1;
```

Common scalar types include `i32` (a signed integer), `u32` (a nonnegative
integer), `f64` (a decimal number), `bool` (true/false), and `char` (one Unicode
character). Rust can often infer the type. A suffix or annotation makes it
explicit:

```rust
let score: u32 = 98;
let distance = 3.5_f64;
let complete = false;
let symbol = 'R';
```

String literals such as `"Ada"` have type `&str`: text borrowed for the lifetime
of the current operation. You will meet owned `String` values on Day 4.

## Functions and `println!`

`fn` defines a function. Parameters require types, and the optional return type
comes after `->`.

```rust
fn double(value: i32) -> i32 {
    value * 2
}
```

`value * 2` is the returned expression because it has no semicolon. A
semicolon makes a statement and changes the final value to `()`, which means
"no useful value" and is pronounced unit.

`println!` is a macro (the `!` is a clue). Curly braces are placeholders:

```rust
println!("Hello, {name}!");
println!("{} days in this tutorial", 7);
println!("Debug view: {:?}", vec![1, 2, 3]);
```

The `{name}` form captures a binding. `{}` formats the next argument in order.
`{:?}` prints a debug representation, useful while learning.

## Run today's example

Read and run [`examples/day01.rs`](../examples/day01.rs):

```console
rustc examples/day01.rs
./day01       # Windows: .\day01.exe
```

Expected output:

```text
Hello, Ada!
Rust learning plan: 7 days
You completed day 1. Progress: 14%
```

The program intentionally rounds an integer percentage. Change the values and
recompile to see the effect.

## Practice

1. Add a variable containing your favorite food and print it.
2. Make a `greet` function take `&str` and return no value.
3. Write a `rectangle_area(width: u32, height: u32) -> u32` function. Test it
   with values 8 and 5.
4. Remove a type annotation from a number, run `rustc`, and put it back. What
   did Rust infer?

## Daily challenge: personalized greeting

Create `day01_challenge.rs`. It should contain:

- a `name` binding;
- an immutable `days` value set to `7`;
- a mutable `completed` value initially `1`;
- a function `progress(completed: u32, total: u32) -> u32`; and
- output saying which day is complete and the percentage.

Expected outcome: the percentage is calculated in a function rather than typed
directly into the output. Keep the `total` variable nonzero to avoid division
by zero.

## Check yourself

Before moving on, you should be able to explain:

- why Rust's `let` bindings are immutable by default;
- why most calculations can infer a type;
- when a function returns an expression; and
- the difference between `cargo run` and direct `rustc`.

[Next: Day 2](day-02.md)
