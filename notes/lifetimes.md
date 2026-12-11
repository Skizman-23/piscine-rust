# Lifetimes

A **lifetime** is **how long a reference is valid**.

Every reference in Rust has a lifetime. Most of the time Rust finds it by itself, and you don't write anything. You only write lifetimes when Rust can't be sure how long a reference should live.

The goal: **a reference must never outlive the data it points to.** (See `ownership_borrowing.md` for references and borrowing.)

Lifetimes exist only at **compile time**. They cost nothing when the program runs.

## 1. The problem: dangling references

```rust
fn main() {
    let r;

    {
        let x = 5;
        r = &x;          // r borrows x
    }                    // x is dropped here

    println!("{}", r);   // ERROR: `x` does not live long enough
}
```

- `x` lives only inside the inner `{ }`.
- `r` lives longer, and it points to `x`.
- After `}`, `x` is gone. `r` would point to nothing (a **dangling reference**).

Rust compares the two lifetimes and refuses to compile. This is the **borrow checker** at work.

```text
r  ----------------------------------------->   (long life)
x         ----------->                          (short life)
                      ^ x dies, but r still uses it
```

The fix is to make sure the data lives at least as long as the reference:

```rust
fn main() {
    let x = 5;
    let r = &x;
    println!("{}", r);   // OK: x lives long enough
}
```

## 2. When do you need to write lifetimes?

A function that **returns a reference** must tell Rust where that reference comes from.

```rust
fn longest(x: &str, y: &str) -> &str {   // ERROR: missing lifetime specifier
    if x.len() > y.len() { x } else { y }
}
```

Rust asks: does the returned reference come from `x` or from `y`? It can't know, because it depends on the values at run time. So we have to describe it.

## 3. Lifetime annotations

A lifetime name starts with an apostrophe `'`. The usual name is `'a` (then `'b`, `'c`, ...).

| Syntax        | Meaning                                  |
| ------------- | ---------------------------------------- |
| `&str`        | a reference (Rust guesses the lifetime)  |
| `&'a str`     | a reference with lifetime `'a`           |
| `&'a mut str` | a mutable reference with lifetime `'a`   |

Declare the lifetime in `< >` after the function name (like generics, see `generics.md`), then use it:

```rust
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    let a = String::from("hello");
    let b = String::from("hi");

    println!("{}", longest(&a, &b));   // hello
}
```

How to read it:

> "For some lifetime `'a`: `x` and `y` both live **at least** as long as `'a`, and the result lives as long as `'a`."

In simple words: **the returned reference is valid only as long as BOTH inputs are valid.** In practice, `'a` becomes the **shorter** of the two lifetimes.

> Important: lifetime annotations **do not change** how long anything lives. They only **describe the relationship** between references, so the compiler can check it.

### See it fail

```rust
fn main() {
    let a = String::from("long string");
    let result;

    {
        let b = String::from("xyz");
        result = longest(a.as_str(), b.as_str());
    }                                  // b is dropped here

    println!("{}", result);            // ERROR: `b` does not live long enough
}
```

The result might point to `b`, and `b` is already gone. If you use `result` **inside** the inner block, it works.

### Only some inputs matter

If the result never comes from a parameter, that parameter doesn't need to share the lifetime:

```rust
fn first<'a>(x: &'a str, y: &str) -> &'a str {
    println!("{}", y);
    x      // always returns x, so only x is tied to the result
}
```

### You can't return a reference to a local value

```rust
fn make() -> &str {                  // ERROR
    let s = String::from("hi");
    &s                               // s is dropped at the end of the function
}
```

Fix: return the owned value (give ownership to the caller).

```rust
fn make() -> String {
    let s = String::from("hi");
    s
}
```

## 4. Lifetimes in structs

If a struct holds a **reference**, you must write a lifetime. It means: "this struct can't live longer than the data it borrows."

```rust
struct Excerpt<'a> {
    part: &'a str,
}

fn main() {
    let text = String::from("Hello world. This is a note.");
    let first = text.split('.').next().unwrap();   // a &str inside text

    let e = Excerpt { part: first };

    println!("{}", e.part);   // Hello world
}
```

The `Excerpt` borrows from `text`, so `text` must stay alive while `e` is used.

If the struct **owns** its data (like `String`), you don't need any lifetime:

```rust
struct Excerpt {
    part: String,      // owns it, no lifetime needed
}
```

### In `impl` blocks

Declare the lifetime after `impl`, and use it in the type name:

```rust
impl<'a> Excerpt<'a> {
    fn get(&self) -> &str {
        self.part
    }
}
```

## 5. Lifetime elision (why you often write nothing)

Rust has **3 rules** that add lifetimes for you. If these rules are enough, you don't write anything.

| # | Rule                                                                                              |
| - | ------------------------------------------------------------------------------------------------- |
| 1 | Each reference **parameter** gets its **own** lifetime.                                           |
| 2 | If there is **exactly one** input lifetime, it is given to all **output** references.             |
| 3 | If one parameter is `&self` or `&mut self`, its lifetime is given to all **output** references.   |

Example of rule 2:

```rust
fn first_word(s: &str) -> &str {      // you write this
    s.split(' ').next().unwrap()
}

fn first_word<'a>(s: &'a str) -> &'a str {   // Rust understands it as this
    s.split(' ').next().unwrap()
}
```

Example of rule 3:

```rust
impl<'a> Excerpt<'a> {
    fn get(&self) -> &str {      // the result gets the lifetime of &self
        self.part
    }
}
```

For `longest(x: &str, y: &str) -> &str` the rules are **not enough**: there are two inputs and no `self`. That is why you must write `'a` there.

## 6. The `'static` lifetime

`'static` means the reference is valid for the **whole program**.

All **string literals** have this lifetime, because the text is stored inside the program itself:

```rust
let s: &'static str = "I live forever";
```

> Don't use `'static` just to make an error go away. Most of the time, the real problem is that the data doesn't live long enough, and you should fix that.

## 7. Lifetimes + generics + traits

You can use all of them together. Lifetimes go first in the `< >` list:

```rust
use std::fmt::Display;

fn longest_with_note<'a, T: Display>(x: &'a str, y: &'a str, note: T) -> &'a str {
    println!("Note: {}", note);
    if x.len() > y.len() { x } else { y }
}
```

## Common errors

| Error message (short)                          | What it means                                              | Usual fix                                         |
| ---------------------------------------------- | ---------------------------------------------------------- | ------------------------------------------------- |
| `missing lifetime specifier`                   | Rust can't tell where the returned reference comes from    | add `<'a>` and `&'a`                              |
| `... does not live long enough`                | a reference outlives the data                              | make the data live longer, or use the result sooner |
| `cannot return reference to local variable`    | you return `&` of something created inside the function    | return the owned value (`String`)                 |

## Quick summary

- A **lifetime** is how long a reference is valid. A reference must **never outlive** its data.
- Rust checks this at **compile time**. There is no cost at run time.
- Annotations look like `'a`. Declare them in `< >`, then write `&'a T`.
- Annotations **don't change** lifetimes. They **describe** how references relate.
- `fn longest<'a>(x: &'a str, y: &'a str) -> &'a str`: the result lives as long as the **shorter** of the inputs.
- A struct that holds a reference needs a lifetime: `struct Excerpt<'a> { part: &'a str }`.
- The 3 **elision rules** mean you often write no lifetimes at all.
- `'static` = valid for the whole program. String literals have it.
- If a struct owns its data (`String`), you don't need a lifetime.