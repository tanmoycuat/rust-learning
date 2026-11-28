# Seven-Day Rust Tutorial

A practical introduction to Rust for people who are comfortable using a
computer but have little or no Rust experience. Plan for about 60–90 minutes
each day: read the lesson, type the code, run the exercises, and finish the
challenge. You do not need to know another programming language first.

## What you will learn

By the end of the week you will be able to:

- compile and run Rust programs with `rustc` and Cargo;
- use variables, functions, loops, and conditions;
- explain ownership, borrowing, and references at a beginner level;
- model data with structs, enums, vectors, and strings;
- use `Option` and `Result` instead of unsafe placeholder values;
- organize, test, and format Rust code; and
- build a small command-line program.

## Setup

1. Install the stable Rust toolchain from
   <https://www.rust-lang.org/tools/install>. The recommended installer is
   `rustup`.
2. Open a new terminal and verify the installation:

   ```console
   rustc --version
   cargo --version
   ```

3. Clone this repository (if you are reading it outside a checkout), open it
   in a terminal, and run a companion program:

   ```console
   rustc examples/day01.rs
   ./day01
   ```

   On Windows, run `.\day01.exe` instead of `./day01`. The generated executable
   is build output; it should not be committed.

Cargo is Rust's usual project, dependency, and build tool. Direct `rustc`
commands above keep the examples in this tutorial easy to run without first
creating a project. Use `cargo new my_project`, then `cargo run` or
`cargo test` inside `my_project` for longer projects.

If the compiler reports an error, read it from the top, identify the line
highlighted by `^`, and change only that issue first. Rust errors are intended
to teach you what the compiler can prove.

## The week

| Day | Focus | Mini-project |
| --- | --- | --- |
| [Day 1 — Start safely](days/day-01.md) | Tooling, variables, types, functions | Personalized greeting |
| [Day 2 — Control the flow](days/day-02.md) | Conditions, loops, expressions, scopes | Guessing game |
| [Day 3 — Ownership and borrowing](days/day-03.md) | Ownership, moves, references, slices | Word-length inspector |
| [Day 4 — Model real data](days/day-04.md) | Strings, vectors, structs, enums | Classroom roster |
| [Day 5 — Handle the absence and errors](days/day-05.md) | `Option`, `Result`, pattern matching, tests | Safe grade calculator |
| [Day 6 — Organize Rust code](days/day-06.md) | Methods, traits, modules, iterators, Cargo | Inventory report |
| [Day 7 — Build something complete](days/day-07.md) | CLI arguments, files, integration | Mini task manager |

## How to use each day

Every lesson contains goals, explanations, a runnable companion program,
practice exercises, an expected outcome, and a challenge. Type rather than
copy examples when possible: the compiler feedback is part of the lesson.
Solutions are deliberately simple, not maximally clever.

The companion programs are under [`examples/`](examples/). They use only the
standard library, so no dependency installation or network access is required.
Compile each one from the repository root:

```console
rustc examples/day01.rs
rustc examples/day02.rs
# Continue with examples/day03.rs through day07.rs.
```

To compile and run Day 6's included unit tests:

```console
rustc --test examples/day06.rs
# Unix:
./day06
# Windows:
.\day06.exe
```

## Next steps after Day 7

- Work through [The Rust Book](https://doc.rust-lang.org/book/) at a slower pace
  and keep notes about compiler errors.
- Try [Rustlings](https://rustlings.rust-lang.org/) for short exercises.
- Rebuild one of the daily projects as a Cargo package with modules and tests.
- Explore one focused topic at a time: generics, lifetimes, concurrency, or
  asynchronous Rust.

Most importantly, keep making small programs. Rust becomes comfortable by
observing how the compiler protects ownership and memory, then revising the
design until the program is both clear and correct.

[Start Day 1](days/day-01.md)
