# Day 2 — Control the Flow

[Home](../README.md) · [Previous: Day 1](day-01.md) · [Next: Day 3](day-03.md)

## Goals

- branch with `if` and `else`;
- repeat work with `for`, `while`, and `loop`;
- use expressions to produce values;
- break a loop with a value; and
- practice tuples and nested scopes.

## Conditions and expressions

Rust conditions use `bool` values and do not silently treat numbers as
booleans:

```rust
let temperature = 18;

if temperature >= 25 {
    println!("Warm");
} else if temperature >= 15 {
    println!("Comfortable");
} else {
    println!("Cool");
}
```

Blocks are expressions too. The value of the last expression becomes the
value of the block:

```rust
let message = if temperature >= 20 { "Warm" } else { "Cool" };
```

Both branches must produce the same type. The semicolon-free `"Warm"` and
`"Cool"` values are returned from the expression.

## Loops

A `for` loop visits a range or collection:

```rust
for day in 1..=3 {
    println!("Day {day}");
}
```

`1..3` excludes 3; `1..=3` includes 3. Rust panics rather than allowing
unchecked out-of-bounds access in normal collection operations.

`while` repeats while a condition is true:

```rust
let mut attempts = 0;
while attempts < 3 {
    attempts += 1;
}
```

`loop` means "repeat indefinitely unless the body exits." `break value`
stops the loop and provides the loop's result:

```rust
let found = loop {
    let answer = 42;
    break answer;
};
```

Use `continue` to skip the rest of the current iteration. Prefer `for` for
known collections and ranges; it is hard to mismanage its bounds.

## Scope and shadowing

A binding lives in its block's scope. Curly braces can create a narrower
scope:

```rust
let points = 5;
{
    let points = points + 2;
    println!("{points}"); // 7
}
println!("{points}"); // 5
```

The inner `let points` is new and *shadows* the outer one. Shadowing can also
change a type in a safe, localized conversion. It differs from mutation:
mutation changes an existing binding; shadowing creates a new binding.

A tuple groups a fixed set of values and may contain different types:

```rust
let player = ("Lin", 3);
let (name, wins) = player;
```

## Run today's example

[`examples/day02.rs`](../examples/day02.rs) simulates a tiny guessing game
without interactive input. Run:

```console
rustc examples/day02.rs
./day02       # Windows: .\day02.exe
```

Expected output contains attempts for 2, 4, 5, and the answer:

```text
2 is too low.
4 is too low.
5 is correct!
Found it in 3 attempts.
```

## Practice

1. Use `if` to print whether a score is below 50, below 80, or at least 80.
2. Sum the even integers from 1 through 20 with a `for` loop.
3. Print a countdown from 5 to 1 with `while`.
4. Return a string from an `if` expression and print it.
5. Deliberately swap a `&str` and integer expression in the two `if` branches;
   observe and then repair the type error.

## Daily challenge: deterministic guessing game

Build a game whose secret is `17`. Keep a list of guesses in an array and use a
`for` loop to compare each guess. For correct input, `break` from the loop.
Count how many guesses were inspected, and use "too low" or "too high" messages.
The program must print "Found 17" once it finds the answer.

Expected outcome: all guesses before the answer are processed, and no guesses
after it are inspected.

## Check yourself

Can you explain inclusive versus exclusive ranges, why a `loop` can return a
value, and when to prefer a `for` loop over manual counter updates?

[Next: Day 3](day-03.md)
