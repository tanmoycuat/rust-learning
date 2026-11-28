# Day 5 — Handle Absence and Errors

[Home](../README.md) · [Previous: Day 4](day-04.md) · [Next: Day 6](day-06.md)

## Goals

- model absence with `Option<T>`;
- return recoverable errors with `Result<T, E>`;
- use `match`, `if let`, and the `?` operator;
- validate input without panicking; and
- write your first unit tests.

## `Option<T>`

Rust has no `null`. A value can be present or absent in a type-safe wrapper:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

That enum exists in the standard prelude; you do not define it yourself.

```rust
let names = vec!["Ada", "Bo"];
match names.get(1) {
    Some(name) => println!("{name}"),
    None => println!("No such student"),
}
```

`unwrap()` extracts `Some` but panics on `None`. It is useful in examples and
tests when absence is a programming bug, but production input should be
handled deliberately. `expect("message")` is similar with a clearer panic.
When there is only one case of interest, `if let` is compact:

```rust
if let Some(name) = names.get(0) {
    println!("{name}");
}
```

## `Result<T, E>`

`Result` represents success or failure:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Parsing text naturally returns a result:

```rust
let parsed: Result<u32, _> = "92".parse();
```

Functions can return an explicit error type. For a beginner program,
`Result<T, String>` is readable:

```rust
fn grade(text: &str) -> Result<u32, String> {
    let score = text
        .parse::<u32>()
        .map_err(|_| String::from("score must be a whole number"))?;

    if score <= 100 {
        Ok(score)
    } else {
        Err(String::from("score must be at most 100"))
    }
}
```

`map_err` changes the parse error into a user-friendly string. The `?`
operator returns an `Err` immediately or extracts the `Ok` value. It works
inside functions whose return type can represent that error. In production,
custom error enums are often clearer than strings.

## Unit tests

Put tests beside code in a `tests` module. `#[cfg(test)]` means the module is
compiled only by a test command.

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_boundary() {
        assert_eq!(grade("100"), Ok(100));
    }
}
```

`assert!` checks a condition, `assert_eq!` checks equality, and `#[test]`
marks a test function. With a Cargo project, run `cargo test`. With one file:

```console
rustc --test examples/day05.rs
./day05       # Windows: .\day05.exe
```

## Run today's example

[`examples/day05.rs`](../examples/day05.rs) validates a grade and includes
three tests:

```console
rustc --test examples/day05.rs
./day05       # Windows: .\day05.exe
```

Expected output is a test summary with all tests passing. Compile it without
`--test` to run the normal command and see valid and invalid examples:

```text
Score 84 accepted.
Could not use "many": score must be a whole number
```

## Practice

1. Add a test for `"101"`.
2. Change `parse_grade` to reject blank input with a specific message.
3. Search a vector with `.iter().find(...)`; print a helpful message if no item
   is found.
4. Replace an `unwrap()` on trusted test data with `expect("fixture is valid")`.
   Which diagnostic would be easier to understand?

## Daily challenge: safe grade calculator

Accept an array of score strings and calculate the average of valid scores.
Do not panic. For invalid entries, print the original text and the error, then
continue. The average function should return `Option<f64>` because an empty
input has no average.

Expected outcome: a mix like `["91", "x", "79"]` produces an average of `85.0`
and one error message.

## Check yourself

You should now know whether `Option` or `Result` models "not found" versus
"operation failed," and why `?` is clearer than repeating `match` boilerplate.

[Next: Day 6](day-06.md)
