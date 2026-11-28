# Day 7 — Build Something Complete

[Home](../README.md) · [Previous: Day 6](day-06.md)

## Goals

- accept command-line arguments;
- separate parsing from application logic;
- read and write a small text file;
- propagate I/O and parsing errors; and
- finish a useful capstone with tests.

## Read command-line arguments

`std::env::args()` iterates over program arguments, including the executable
name. Collecting to a vector is simple for a small CLI:

```rust
let arguments: Vec<String> = std::env::args().collect();
```

For `"tasks.exe add Buy tea"`, arguments are:

```text
["tasks.exe", "add", "Buy", "tea"]
```

Validate lengths before indexing, then turn arguments after the command into
one task with `join(" ")`. Calling `std::process::exit(1)` is appropriate at
the command-line boundary, but library logic should return `Result` instead.

## A small data format

The companion program stores one line per task in `tasks.txt`. A real
application would choose a structured format and a safe write strategy, but a
line-oriented format is easy to inspect.

```rust
use std::fs;

let existing = match fs::read_to_string("tasks.txt") {
    Ok(text) => text,
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
    Err(error) => return Err(error.to_string()),
};
```

`OpenOptions` can append text while `write` can replace a file. Always ask
whether appending or replacing is intended:

```rust
use std::io::Write;
use std::fs::OpenOptions;

let mut file = OpenOptions::new()
    .create(true)
    .append(true)
    .open("tasks.txt")?;
writeln!(file, "{task}")?;
```

The `?` in this example assumes the function returns an I/O-compatible error
type. Returning `io::Result<T>` is straightforward when operations all produce
`io::Error`; convert command errors to text at the CLI boundary.

## Command design

Give the program a tiny, documented interface:

```text
task_manager add <text>   Add one task
task_manager list         Print numbered tasks
task_manager clear        Remove all saved tasks
```

Parsing into an enum keeps spelling and argument validation in one place:

```rust
enum Command {
    Add(String),
    List,
    Clear,
}
```

Once parsed, execute `Command::Add(text)`, and use `match` exhaustively. Keep
`main` small:

```rust
fn main() {
    if let Err(message) = run() {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}
```

`run()` performs all work and returns `Result<(), String>`. This arrangement
is easy to test because command behavior is not hidden in `main`.

## Run the capstone

Build [`examples/day07.rs`](../examples/day07.rs), then use a path in a
temporary location so it does not alter the repository:

```console
rustc examples/day07.rs
./day07 add Learn Rust
./day07 add Write a CLI
./day07 list
./day07 clear
```

On Windows, replace `./day07` with `.\day07.exe`. The program saves tasks in
`rust_tasks.txt` in the current directory. Example output after two tasks:

```text
Added: Learn Rust
Added: Write a CLI
1. Learn Rust
2. Write a CLI
```

Run its unit tests with:

```console
rustc --test examples/day07.rs
./day07
```

## Capstone challenge

Turn the companion into your own project:

1. Run `cargo new task_manager` and move the logic under `src/`.
2. Model `Command`, `Task`, and a file-backed `TaskStore`.
3. Add parsing tests for missing `add` text and unknown commands.
4. Write to a dedicated test temporary directory rather than real user data.
5. Add a `remove <number>` command that rejects zero and reports missing tasks.
6. Run `cargo fmt --check`, `cargo test`, and `cargo clippy -- -D warnings`.

Expected outcome: adding, listing, and clearing work across separate process
runs because tasks are persisted to disk. Invalid commands exit with status 1
and print a clear message to standard error.

## Final project checklist

Your code is complete for this week when it:

- makes ownership of strings and collections visible;
- uses `Result` for failures instead of pretending they succeeded;
- validates array and command indexes before accessing them;
- has tests for both valid and invalid behavior; and
- contains names and functions that explain its intent.

## What to study next

Choose one extension rather than learning every advanced concept at once:

- **clean abstractions:** generics and lifetimes;
- **larger data:** modules, workspaces, and crates from crates.io;
- **performance:** iterators, benchmarks, and release builds;
- **systems work:** threading, channels, and concurrency; or
- **I/O at scale:** traits, custom errors, and asynchronous Rust.

Revisit each day and replace challenge scaffolding with your own choices.
Small programs with a complete test and error path are more valuable than
large unfinished experiments.

[Back to the course index](../README.md)
