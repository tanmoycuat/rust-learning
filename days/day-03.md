# Day 3 — Ownership and Borrowing

[Home](../README.md) · [Previous: Day 2](day-02.md) · [Next: Day 4](day-04.md)

## Goals

- explain why every owned value has one owner;
- recognize when a value moves;
- borrow immutably and mutably;
- understand slices; and
- use references in function parameters.

## Why ownership exists

Ownership lets Rust free heap memory without a garbage collector and without
asking you to call `free`:

1. every value has one owner;
2. there can be only one owner at a time; and
3. the value is dropped when its owner goes out of scope.

A `String` owns heap-allocated text:

```rust
let message = String::from("hello");
let moved = message;       // ownership moves to `moved`
println!("{moved}");
// println!("{message}");  // compiler error: moved value
```

Simple fixed-size values such as integers are `Copy`, so assignment duplicates
them instead of moving them. `Clone` explicitly creates a new owned value, but
copying a large value can be expensive:

```rust
let message = String::from("hello");
let copied = message.clone();
println!("{message} and {copied}");
```

Rust's move analysis is compile-time bookkeeping; it does not automatically
make moved values physically move in memory.

## Borrowing

Use `&` to lend read-only access:

```rust
fn length(text: &String) -> usize {
    text.len()
}

let title = String::from("Rust");
println!("{}", length(&title));
```

The better general parameter is often `&str` because it accepts both
`String` references and string literals:

```rust
fn length(text: &str) -> usize {
    text.len()
}
```

At any moment Rust permits either one mutable reference or any number of
immutable references, but not both kinds overlapping. This rule prevents an
alias from observing a value while another alias changes it:

```rust
let mut count = 1;
let view = &count;
println!("{view}");
let change = &mut count;
*change += 1;
```

This is valid because the immutable borrow is no longer used before the
mutable borrow begins. The `*` dereferences the reference so its target can be
changed.

## Slices

A slice is a borrowed view of a contiguous sequence. `&str` is a string slice.
An array or vector slice uses `&[T]`:

```rust
let numbers = [10, 20, 30, 40];
let middle = &numbers[1..3];
println!("{middle:?}");
```

`middle` does not own the integers and does not copy them. Range bounds are
checked, and a slice cannot outlive the owner. In this lesson, let the
compiler tell you where a borrow must end.

## Run today's example

[`examples/day03.rs`](../examples/day03.rs) borrows a sentence, reports its
length, and mutates a counter through a mutable reference.

```console
rustc examples/day03.rs
./day03       # Windows: .\day03.exe
```

Expected output:

```text
"Learning Rust" has 13 characters
First letter: L
Visits after recording one: 1
```

`len()` counts bytes, not display characters. For this ASCII sentence those
are equal. Use Unicode strings later and count with `chars().count()` when you
mean characters.

## Practice

1. Make a `String`, move it, and deliberately use the old binding to see the
   diagnostic. Repair it with either a borrow or `clone()`.
2. Change `word_count(&str) -> usize` to count words with `split_whitespace()`.
3. Create an array and borrow a three-element slice. Print it with `{:?}`.
4. Write `append_visit(count: &mut u32)` and call it twice.

## Daily challenge: word-length inspector

Write a function that accepts `&str` and returns the length of the longest
word. Split with `split_whitespace()`. In `main`, create an owned `String`,
borrow it into the function, and print it afterward. Successfully printing the
original proves that calling the function did not move it.

Expected outcome: `"ownership makes programs reliable"` reports a longest word
of `9` bytes. Avoid using `unwrap()`; this challenge can initialize the result
to zero.

## Check yourself

You are ready for Day 4 when you can distinguish moving from borrowing and
explain why `&T` and `&mut T` access the same value under different rules.

[Next: Day 4](day-04.md)
