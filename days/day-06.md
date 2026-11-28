# Day 6 — Organize Rust Code

[Home](../README.md) · [Previous: Day 5](day-05.md) · [Next: Day 7](day-07.md)

## Goals

- define shared behavior with traits;
- organize types into modules;
- process collections with iterators;
- use Cargo to manage a multi-file project; and
- format and lint a program.

## Traits and methods

A trait describes behavior a type can implement:

```rust
trait Priced {
    fn price_cents(&self) -> u32;
}

struct Book {
    title: String,
    cents: u32,
}

impl Priced for Book {
    fn price_cents(&self) -> u32 {
        self.cents
    }
}
```

Traits resemble interfaces, but can also provide default method bodies.
Standard traits include `Debug` for `{:?}`, `Clone` for `clone()`, and
`Display` for user-facing `{}` output. `#[derive(Debug, Clone)]` asks Rust to
generate a conventional implementation when the fields support it.

Generic functions can accept any type with required behavior:

```rust
fn is_expensive<T: Priced>(item: &T) -> bool {
    item.price_cents() > 2_000
}
```

## Modules

Modules control organization and visibility. Inside `src/main.rs`:

```rust
mod inventory {
    pub struct Item {
        pub name: String,
        pub quantity: u32,
    }
}

use inventory::Item;
```

Items are private by default. `pub` exposes them to their parent; explicit
public parts make the API easier to reason about. A real project can place the
module in `src/inventory.rs` and keep `mod inventory;` in `main.rs`.

Keep today's companion in one file for simple `rustc` execution. It contains a
module, a trait, iterator pipelines, and a test.

## Iterators

Iterator methods transform sequences without manual indexes:

```rust
let values = vec![2, 4, 5];
let total: i32 = values.iter()
    .filter(|value| **value % 2 == 0)
    .sum();
```

`iter()` yields references, so the closure receives `&&?` in some combinations
of methods; Rust's convenience operators and method calls can be confusing at
first. Prefer readable pipelines and let compiler errors guide reference use.
Common adapters are `map`, `filter`, and `find`. A consumer such as `sum`,
`collect`, or `count` performs the work. Iterators are lazy: adapters do not
run until a consumer asks for values.

```rust
let doubled: Vec<_> = values.iter().map(|value| value * 2).collect();
```

## Cargo workflow

Try this in a temporary Cargo project:

```console
cargo new inventory_report
cd inventory_report
cargo run
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

`cargo fmt` formats source. `cargo check` checks code quickly.
`cargo clippy` uses extra lint analysis; a first install created by rustup may
require `rustup component add clippy rustfmt`. `cargo build --release` enables
optimized release compilation, which is slower to build but faster to run.

## Run today's example

```console
rustc --test examples/day06.rs
./day06       # Windows: .\day06.exe
```

All tests should pass. Compile normally to see:

```text
2 items need restocking:
  - notebook: 1 left
  - marker: 0 left
```

## Practice

1. Implement a `Labelled` trait with a `label()` method for `Item`.
2. Use `.filter(...).map(...).collect::<Vec<_>>()` to build low-stock names.
3. Split the inventory into `src/lib.rs` and `src/main.rs` inside a Cargo
   project.
4. Run `cargo fmt`, then deliberately avoid `cargo clippy` warnings rather than
   suppressing them.

## Daily challenge: inventory report

Represent stock as a struct with a name and quantity. Implement `LowStock`,
then use iterator methods to count and display items with quantity below 2.
Test `low_stock_count`.

Expected outcome: the report is computed from data and no item names are
hard-coded in the reporting function.

## Check yourself

Can you name the distinction between a type's inherent `impl` methods and its
trait implementations, and why module-private defaults are useful?

[Next: Day 7](day-07.md)
