# Iterators in Rust

An **iterator** is something that gives you the items of a collection **one by one**. You can use it to go through a `Vec`, an array, a range, and more.

Every iterator has a method called `next()`. Each time you call it, you get the next item. When there are no more items, you get `None`.

## Example

```rust
pub fn iterators() {
    let numbers = vec![10, 20, 30];

    let mut it = numbers.iter();

    println!("{:?}", it.next()); // Some(10)
    println!("{:?}", it.next()); // Some(20)
    println!("{:?}", it.next()); // Some(30)
    println!("{:?}", it.next()); // None
}
```

**Output:**

```text
Some(10)
Some(20)
Some(30)
None
```

### How to read a line

```rust
let mut it = numbers.iter();
```

| Part        | Meaning                                                |
| ----------- | ------------------------------------------------------ |
| `let mut`   | `mut` is needed, because `next()` changes the iterator |
| `it`        | the name of the iterator                               |
| `numbers`   | the collection (a `Vec`)                               |
| `.iter()`   | creates an iterator that borrows the items             |

## What does `next()` return?

| Value        | Meaning                      |
| ------------ | ---------------------------- |
| `Some(item)` | there is an item, here it is |
| `None`       | no more items, the end       |

This is the type `Option` (see `option.md` if you have it).

## 1. The `for` loop uses an iterator

A `for` loop calls `next()` for you until it gets `None`.

```rust
let numbers = vec![10, 20, 30];

for n in numbers.iter() {
    println!("{}", n);
}
```

Ranges are iterators too:

```rust
for i in 1..=3 {
    println!("{}", i);   // 1 2 3
}
```

## 2. Three ways to create an iterator

| Method          | Gives you                             | Can the collection be used after? |
| --------------- | ------------------------------------- | --------------------------------- |
| `.iter()`       | `&T` (read-only reference)            | Yes                               |
| `.iter_mut()`   | `&mut T` (can change the item)        | Yes                               |
| `.into_iter()`  | `T` (the real value, takes ownership) | No (it is moved)                  |

```rust
let mut v = vec![1, 2, 3];

for x in v.iter() {        // read only
    println!("{}", x);
}

for x in v.iter_mut() {    // change each item
    *x += 10;
}
println!("{:?}", v);       // [11, 12, 13]

for x in v.into_iter() {   // take ownership
    println!("{}", x);
}
// println!("{:?}", v);    // ERROR: v was moved
```

> `*x` means "the value that `x` points to". You need it to change the real value.

## 3. Adapters and consumers

Iterators have many useful methods. They are in two groups.

**Adapters** change the iterator into a new iterator (`map`, `filter`).
**Consumers** use the iterator and give a final result (`collect`, `sum`, `count`).

```rust
let numbers = vec![1, 2, 3, 4, 5, 6];

let result: Vec<i32> = numbers
    .iter()
    .filter(|n| *n % 2 == 0)   // keep only even numbers
    .map(|n| n * 2)            // double each one
    .collect();                // build a new Vec

println!("{:?}", result);      // [4, 8, 12]
```

| Method        | What it does                            | Type     |
| ------------- | --------------------------------------- | -------- |
| `map(...)`    | changes each item                       | adapter  |
| `filter(...)` | keeps only items that match a condition | adapter  |
| `collect()`   | puts the items into a new collection    | consumer |
| `sum()`       | adds all items                          | consumer |
| `count()`     | counts the items                        | consumer |

```rust
let total: i32 = numbers.iter().sum();
println!("{}", total);                    // 21

let how_many = numbers.iter().count();
println!("{}", how_many);                 // 6
```

The part inside `|...|` is a **closure** (a small function without a name). `|n| n * 2` is like `fn(n) -> n * 2`.

## 4. Iterators are lazy

An iterator **does nothing** until you use a consumer. Adapters only describe what to do.

```rust
let v = vec![1, 2, 3];

v.iter().map(|n| n * 2);   // does nothing! (Rust gives a warning)

let doubled: Vec<i32> = v.iter().map(|n| n * 2).collect();  // now it works
```

## 5. Your own iterator

You can make your own iterator by writing the `next` method.

```rust
struct Counter {
    current: u32,
}

impl Iterator for Counter {
    type Item = u32;                  // the type of each item

    fn next(&mut self) -> Option<u32> {
        if self.current < 3 {
            self.current += 1;
            Some(self.current)
        } else {
            None
        }
    }
}

fn main() {
    let counter = Counter { current: 0 };

    for n in counter {
        println!("{}", n);   // 1 2 3
    }
}
```

## Careful

- `.iter()` gives **references** (`&i32`), not values. That is why you sometimes see `*n`.
- You need `mut` when you call `next()` by hand.
- Without a consumer (`collect`, `sum`, `for`), nothing runs.
- After `.into_iter()`, the original collection cannot be used.

## Quick summary

- An iterator gives items one by one with `next()`.
- `next()` returns `Some(item)` or `None` at the end.
- `for` loops use iterators automatically.
- `.iter()` borrows, `.iter_mut()` can change, `.into_iter()` takes ownership.
- Adapters (`map`, `filter`) make a new iterator. Consumers (`collect`, `sum`, `count`) give the final result.
- Iterators are lazy: they only run when a consumer is used.
- You can make your own with `impl Iterator` and the `next` method.