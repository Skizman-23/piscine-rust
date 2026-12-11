# Macros

A **macro** is **code that writes other code**. This happens **at compile time**, before the program is built. This idea is called **metaprogramming**.

You already use macros all the time. Every name that ends with `!` is a macro:

```rust
println!("Hello");
let v = vec![1, 2, 3];
let s = format!("{} + {}", 1, 2);
```

## Function vs macro

| Feature             | Function (`fn`)                 | Macro (`name!`)                   |
| ------------------- | ------------------------------- | --------------------------------- |
| Input               | **values** (numbers, text, ...) | **pieces of code**                |
| Number of arguments | fixed                           | can be **any number**             |
| When does it work?  | while the program **runs**      | while the program is **compiled** |
| Output              | a value                         | new **Rust code**                 |
| How to call         | `add(1, 2)`                     | `println!("hi")`                  |

## Why do we need macros?

### 1. Any number of arguments

A normal function must have a fixed number of parameters, each with a fixed type. A macro does not have this limit.

```rust
println!("Hello");                  // 1 argument
println!("x = {}, y = {}", 1, 2);   // 3 arguments
```

You can't write a normal function `println` that accepts both lines.

### 2. Generate repeated code

`#[derive(Debug, Clone)]` reads your struct, sees its field names, and **writes the `impl` code for you**.

```rust
#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}
```

Without the macro, you would have to write all the `impl Debug for Point` and `impl Clone for Point` code by hand (see `traits.md`).

### 3. Work at compile time

A macro is replaced by normal Rust code **before** the final compile. So:

- Errors in the generated code are found **when you compile**, not when the program runs.
- There is **no extra cost while the program runs**. The result is plain Rust code.

## Two kinds of macros

### 1. Declarative macros (`macro_rules!`)

- Called with `!`, for example `println!`, `vec!`, `format!`, `panic!`.
- Work like a `match`: the macro compares the code you give it to a **pattern**, and replaces it with a **template**.

Common ones:

| Macro        | What it does                           |
| ------------ | -------------------------------------- |
| `println!`   | print a line                           |
| `format!`    | create a `String` from a format        |
| `vec!`       | create a `Vec` from values             |
| `panic!`     | stop the program with an error message |
| `assert!`    | crash if a condition is false          |
| `assert_eq!` | crash if two values are not equal      |
| `todo!`      | mark code you will write later         |

### Write your own macro

```rust
macro_rules! say_hello {
    () => {
        println!("Hello!");
    };
    ($name:expr) => {
        println!("Hello, {}!", $name);
    };
}

fn main() {
    say_hello!();            // Hello!
    say_hello!("Ali");       // Hello, Ali!
}
```

How to read it:

- `macro_rules! say_hello` creates a macro named `say_hello`.
- Each line `pattern => template;` is an **arm**, like in `match` (see `control_flow.md`).
- `()` is the pattern for "no arguments".
- `$name:expr` means "capture any expression and call it `$name`".
- Define the macro **before** you use it in the file.

### A macro with any number of arguments

```rust
macro_rules! sum {
    ($($x:expr),*) => {
        0 $(+ $x)*
    };
}

fn main() {
    println!("{}", sum!(1, 2, 3));      // 6
    println!("{}", sum!(10, 20));       // 30
}
```

`sum!(1, 2, 3)` is replaced with `0 + 1 + 2 + 3`.

- `$( ... ),*` means "repeat this part, separated by commas, zero or more times".

### 2. Procedural macros

This kind is more powerful. It is a **real Rust function** that receives the code as a stream of tokens (`TokenStream`), reads it, and returns new code.

There are 3 forms:

| Form              | Looks like                   | What it does                                                         |
| ----------------- | ---------------------------- | -------------------------------------------------------------------- |
| **Derive**        | `#[derive(Debug, Clone)]`    | writes `impl` blocks for a struct or enum                            |
| **Attribute**     | `#[test]`, `#[tokio::main]`  | changes or wraps the item below it                                   |
| **Function-like** | `sqlx::query!("SELECT ...")` | looks like `println!`, but can check code (like SQL) while compiling |

> Writing your own procedural macro is an advanced topic. It needs its own special crate. At the start, it is enough to **use** them.

## What happens when you compile?

```text
1. Your code (text)
        |  parsing
        v
2. Tree of code (AST)
        |  macros run here: vec![], println!, #[derive(...)]
        v
3. Bigger tree, with all macros replaced by normal Rust code
        |
        v
4. Type checking and borrow checking
        |
        v
5. Final program
```

Macros are expanded **before** type checking and the borrow checker. This is why the generated code must also be correct Rust code.

## Tip: see the generated code

You can look at what a macro creates. Install the tool once:

```text
cargo install cargo-expand
```

Then run it in your project:

```text
cargo expand
```

## Quick summary

- A macro is **code that writes code**, and it works **at compile time**.
- A name ending with `!` is a (function-like) macro: `println!`, `vec!`, `format!`.
- Macros can take **any number of arguments**. Normal functions can't.
- **Declarative** macros (`macro_rules!`) match a pattern and fill in a template, like `match`.
- **Procedural** macros are Rust functions that read code and produce new code. They come in 3 forms: **derive**, **attribute**, **function-like**.
- `#[derive(Debug, Clone)]` is a macro that writes trait code for you.
- Macros are expanded **before** type checking, and they add no cost at run time.
