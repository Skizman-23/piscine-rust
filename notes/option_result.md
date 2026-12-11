# Option and Result in Rust

Rust has **no `null`**. Instead, it uses two special types to handle "maybe there is no value" and "maybe something went wrong":

- **`Option`**: a value that may be there or not.
- **`Result`**: an operation that may succeed or fail.

Both are **enums** (a type that can be one of several variants). Rust forces you to handle every case, so your program is safer.

## 1. Option

`Option<T>` has two variants:

| Variant      | Meaning                    |
| ------------ | -------------------------- |
| `Some(value)` | there is a value           |
| `None`       | there is no value          |

This is how Rust defines it:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

`T` is a placeholder for any type: `Option<i32>`, `Option<String>`, and so on.

### Example

```rust
pub fn divide(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None            // cannot divide by zero, no value
    } else {
        Some(a / b)     // there is a value
    }
}

fn main() {
    println!("{:?}", divide(10, 2)); // Some(5)
    println!("{:?}", divide(10, 0)); // None
}
```

**Output:**

```text
Some(5)
None
```

> `{:?}` is the debug placeholder. It prints `Some(5)` and `None` in a readable way. `{}` does not work for `Option`.

### How to read it

```rust
fn divide(a: i32, b: i32) -> Option<i32>
```

| Part           | Meaning                                                    |
| -------------- | ---------------------------------------------------------- |
| `-> Option<i32>` | the function returns either `Some(i32)` or `None`        |
| `Some(a / b)`  | wrap the value in `Some` to say "here is a value"          |
| `None`         | say "no value" (no wrapping needed)                        |

### Using an Option

You cannot use an `Option<i32>` like a normal `i32`. You must **open** it first.

```rust
let x: Option<i32> = Some(5);
// let y = x + 1;   // ERROR: x is Option<i32>, not i32
```

#### Way 1: `match`

```rust
match divide(10, 2) {
    Some(n) => println!("result: {}", n),
    None => println!("cannot divide"),
}
```

`match` must cover **all** variants. If you forget `None`, Rust gives an error.

#### Way 2: `if let`

Use it when you only care about one case.

```rust
if let Some(n) = divide(10, 2) {
    println!("result: {}", n);
}
```

#### Way 3: helper methods

```rust
let a = divide(10, 2);
let b = divide(10, 0);

println!("{}", a.is_some());        // true
println!("{}", b.is_none());        // true

println!("{}", a.unwrap_or(0));     // 5
println!("{}", b.unwrap_or(0));     // 0  (default value)
```

| Method            | What it does                                              |
| ----------------- | --------------------------------------------------------- |
| `is_some()`       | `true` if it is `Some`                                    |
| `is_none()`       | `true` if it is `None`                                    |
| `unwrap()`        | gives the value, but **crashes (panic)** if it is `None`  |
| `expect("msg")`   | like `unwrap`, but crashes with your message              |
| `unwrap_or(x)`    | gives the value, or `x` if it is `None`                   |
| `map(...)`        | changes the value inside `Some`, `None` stays `None`      |

```rust
let n = Some(5);
let doubled = n.map(|x| x * 2);
println!("{:?}", doubled);   // Some(10)
```

### Where do you see Option?

Many standard functions return an `Option`:

```rust
let v = vec![10, 20, 30];

println!("{:?}", v.get(1));    // Some(20)
println!("{:?}", v.get(99));   // None  (no crash!)
// v[99] would crash the program
```

## 2. Result

`Result<T, E>` has two variants:

| Variant    | Meaning                                  |
| ---------- | ---------------------------------------- |
| `Ok(value)` | it worked, here is the value (type `T`) |
| `Err(error)` | it failed, here is the error (type `E`) |

This is how Rust defines it:

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### Example

```rust
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    println!("{:?}", divide(10, 2)); // Ok(5)
    println!("{:?}", divide(10, 0)); // Err("cannot divide by zero")
}
```

**Output:**

```text
Ok(5)
Err("cannot divide by zero")
```

### How to read it

```rust
fn divide(a: i32, b: i32) -> Result<i32, String>
```

| Part                  | Meaning                                       |
| --------------------- | --------------------------------------------- |
| `Result<i32, String>` | success gives an `i32`, failure gives a `String` |
| `Ok(a / b)`           | return success with a value                   |
| `Err(...)`            | return failure with an error message          |

### Using a Result

```rust
match divide(10, 0) {
    Ok(n) => println!("result: {}", n),
    Err(e) => println!("error: {}", e),
}
```

Helper methods are similar to `Option`:

```rust
let a = divide(10, 2);
let b = divide(10, 0);

println!("{}", a.is_ok());          // true
println!("{}", b.is_err());         // true

println!("{}", a.unwrap_or(0));     // 5
println!("{}", b.unwrap_or(0));     // 0
```

| Method          | What it does                                             |
| --------------- | -------------------------------------------------------- |
| `is_ok()`       | `true` if it is `Ok`                                     |
| `is_err()`      | `true` if it is `Err`                                    |
| `unwrap()`      | gives the value, but **crashes (panic)** if it is `Err`  |
| `expect("msg")` | like `unwrap`, but crashes with your message             |
| `unwrap_or(x)`  | gives the value, or `x` if it is `Err`                   |
| `map(...)`      | changes the value inside `Ok`, `Err` stays the same      |

### Where do you see Result?

Anything that can fail returns a `Result`: parsing, reading files, network.

```rust
let a = "42".parse::<i32>();
let b = "abc".parse::<i32>();

println!("{:?}", a);   // Ok(42)
println!("{:?}", b);   // Err(ParseIntError { kind: InvalidDigit })
```

## 3. The `?` operator

`?` is a short way to say: "if this is an error, return the error now. If it is OK, give me the value."

```rust
use std::num::ParseIntError;

fn add_strings(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;   // if it fails, leave the function with Err
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", add_strings("3", "4"));    // Ok(7)
    println!("{:?}", add_strings("3", "abc"));  // Err(ParseIntError { kind: InvalidDigit })
}
```

Without `?`, you would need a long `match` for every line:

```rust
let x: i32 = match a.parse() {
    Ok(n) => n,
    Err(e) => return Err(e),
};
```

Rules for `?`:

- It only works in a function that returns `Result` (or `Option`).
- With `Result`, the function must return a `Result`. With `Option`, the function must return an `Option`.
- It does not work in a `main` that returns nothing. You can make `main` return a `Result`:

```rust
fn main() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "42".parse()?;
    println!("{}", n);
    Ok(())
}
```

## 4. Option and Result together

You can turn an `Option` into a `Result` with `ok_or`:

```rust
let name: Option<&str> = None;

let r: Result<&str, String> = name.ok_or(String::from("no name"));
println!("{:?}", r);   // Err("no name")
```

## Option vs Result

| Feature         | `Option<T>`                    | `Result<T, E>`                          |
| --------------- | ------------------------------ | --------------------------------------- |
| Variants        | `Some(T)`, `None`              | `Ok(T)`, `Err(E)`                       |
| Use it when     | a value may be missing         | an operation may fail                   |
| Explains why?   | No (just "nothing")            | Yes (the `Err` holds the error)         |
| Example         | `v.get(5)`                     | `"abc".parse::<i32>()`                  |

## Careful

- `unwrap()` and `expect()` **crash the program** on `None` / `Err`. Use them only for quick tests or when you are 100% sure.
- You must handle both cases. Rust will not let you ignore them (for `match`).
- `Some(5)` is not the same type as `5`. You must open it first.
- A `Result` that you ignore gives a warning: `unused Result that must be used`.

## Quick summary

- Rust has no `null`. Use `Option` for "maybe no value".
- `Option<T>`: `Some(value)` or `None`.
- Use `Result<T, E>` for "maybe an error".
- `Result<T, E>`: `Ok(value)` or `Err(error)`.
- Open them with `match`, `if let`, or methods like `unwrap_or`.
- `unwrap()` / `expect()` panic if there is no value or an error.
- `?` returns the error early, or gives the value.
- `ok_or` turns an `Option` into a `Result`.