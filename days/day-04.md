# Day 4 — Model Real Data

[Home](../README.md) · [Previous: Day 3](day-03.md) · [Next: Day 5](day-05.md)

## Goals

- grow strings and vectors;
- iterate over borrowed and owned values;
- group fields with a struct;
- represent alternatives with an enum; and
- destructure values with `match`.

## Strings and vectors

An owned `String` can grow:

```rust
let mut title = String::from("Rust");
title.push(' ');
title.push_str("learner");
```

A `Vec<T>` stores a variable-length sequence of one type:

```rust
let mut scores = vec![82, 91];
scores.push(88);
```

`println!("{scores:?}")` uses the debug formatter to inspect the vector.
Iterate by reference when the loop should not take ownership:

```rust
for score in &scores {
    println!("{score}");
}
```

Here `score` is `&i32`. Rust automatically dereferences it for display.
Iterate with `&mut scores` to modify elements, or `scores.into_iter()` when the
vector may be consumed after the loop.

Indexing `scores[0]` assumes the element exists and panics if it does not.
`scores.get(0)` returns an `Option<&i32>` and allows safe handling. You will
learn `Option` formally tomorrow.

## Structs

A struct gives names and types to related fields:

```rust
struct Student {
    name: String,
    score: u32,
}

let student = Student {
    name: String::from("Ada"),
    score: 91,
};
```

Ownership is explicit: `String` makes the struct own its name. Field access
uses `student.score`. Add `#[derive(Debug)]` above a struct to enable `{:?}`.

An `impl` block gives a type methods. `&self` borrows the value, `&mut self`
changes it, and `self` takes ownership:

```rust
impl Student {
    fn passed(&self) -> bool {
        self.score >= 60
    }
}
```

Call an instance method with `student.passed()`. Associated functions that do
not receive `self`, such as `String::from`, are called with `Type::function()`.

## Enums and `match`

An enum names one alternative from a closed set. Variants may carry data:

```rust
enum Status {
    Present,
    Absent,
    Excused(String),
}
```

`match` checks every variant:

```rust
let status = Status::Excused(String::from("appointment"));

match status {
    Status::Present => println!("present"),
    Status::Absent => println!("absent"),
    Status::Excused(reason) => println!("excused: {reason}"),
}
```

The compiler requires every variant. This makes new enum variants visible at
every `match` site and prevents forgotten cases.

## Run today's example

[`examples/day04.rs`](../examples/day04.rs) models a roster:

```console
rustc examples/day04.rs
./day04       # Windows: .\day04.exe
```

Expected output:

```text
Ada: 91 (present, passed)
Bo: 72 (excused, passed)
Cy: 48 (present, needs review)
Class size: 3
```

## Practice

1. Push another student into the roster vector.
2. Add a mutable `credits` field and a method that increments it.
3. Add an `Honors` student status variant and handle it in `match`.
4. Calculate the class average. Borrowing the vector lets you still print it
   afterward.

## Daily challenge: classroom roster

Create `Student` and `Attendance` types. A student owns a `String` name and
`u32` score and stores attendance. Build a `Vec<Student>`, iterate by
reference, and print one line for each student. Add a method that returns
whether the student passed.

Expected outcome: adding a student changes one data structure, while the
printing logic continues to work for every entry.

## Check yourself

Explain why a vector uses one element type, why iterating by `&` preserves
ownership, and how an enum differs from a struct.

[Next: Day 5](day-05.md)
