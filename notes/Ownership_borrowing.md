# Ownership and Borrowing

Ownership is the most special idea in Rust. It is how Rust manages memory **safely**, without a garbage collector and without you freeing memory by hand.

Think of it like a book:

- If you **own** the book, it is yours. When you throw it away, it is gone.
- If someone **borrows** your book, they can read it, but it is still yours.

## 1. Ownership

### The 3 rules

1. Every value has **one owner** (a variable).
2. There can be only **one owner at a time**.
3. When the owner goes **out of scope**, the value is **dropped** (its memory is freed).

### Scope

A **scope** is the area between `{ }` where a variable lives.

```rust
fn main() {
    {
        let s = String::from("hello"); // s is created here
        println!("{}", s);
    } // s goes out of scope here, so the String is dropped

    // println!("{}", s); // ERROR: s does not exist anymore
}
```

Rust frees the memory for you at the closing `}`. You don't need to do anything.

## 2. Move

When you give a value to another variable, the ownership **moves**.

```rust
let s1 = String::from("hello");
let s2 = s1;                 // ownership moves from s1 to s2

println!("{}", s2);          // OK
// println!("{}", s1);       // ERROR: s1 is not valid anymore
```

Why? Rule 2: only one owner at a time. Now `s2` is the owner, and `s1` can't be used. This stops two variables from freeing the same memory.

### Copy types

Simple types like numbers are **copied**, not moved. They are small and cheap to copy.

```rust
let a = 5;
let b = a;                   // a is copied

println!("{} {}", a, b);     // OK: both work
```

Types that are copied:

| Type                         | Moved or copied? |
| ---------------------------- | ---------------- |
| `i32`, `u8`, `i64`, ...      | copied           |
| `f64`, `f32`                 | copied           |
| `bool`                       | copied           |
| `char`                       | copied           |
| `&str`                       | copied (it's just a reference) |
| `String`                     | **moved**        |

### `clone()`

If you want **two separate copies** of a `String`, use `.clone()`:

```rust
let s1 = String::from("hello");
let s2 = s1.clone();         // makes a real copy of the data

println!("{} {}", s1, s2);   // OK: both work
```

`clone()` can be slow for big data, so use it only when you need it.

## 3. Ownership and functions

Passing a value to a function **moves** it, just like `let s2 = s1`.

```rust
fn print_it(text: String) {
    println!("{}", text);
} // text is dropped here

fn main() {
    let s = String::from("hi");
    print_it(s);             // s is moved into the function

    // println!("{}", s);    // ERROR: s was moved
}
```

Numbers don't have this problem, because they are copied:

```rust
fn show(n: i32) {
    println!("{}", n);
}

fn main() {
    let x = 10;
    show(x);
    println!("{}", x);       // OK: x was copied
}
```

One way to keep using the value is to return it from the function:

```rust
fn print_it(text: String) -> String {
    println!("{}", text);
    text                     // give ownership back
}

fn main() {
    let s = String::from("hi");
    let s = print_it(s);     // get it back
    println!("{}", s);       // OK
}
```

This works, but it is annoying. There is a better way: **borrowing**.

## 4. Borrowing

**Borrowing** means using a value **without taking ownership**. You do this with a **reference**, written with `&`.

```rust
fn print_it(text: &String) {
    println!("{}", text);
}

fn main() {
    let s = String::from("hi");
    print_it(&s);            // lend s to the function

    println!("{}", s);       // OK: s is still ours
}
```

- `&s` means "a reference to `s`" (a borrow).
- The type `&String` means "a reference to a String".
- The function can **read** the value, but it does not own it. So nothing is dropped when the function ends.

> Tip: for text, it is better to write the parameter as `&str`. It accepts both `"hello"` and `&my_string`.
>
> ```rust
> fn print_it(text: &str) {
>     println!("{}", text);
> }
> ```

### Immutable references `&`

A normal reference is **read-only**. You can't change the value through it.

```rust
fn add_world(text: &String) {
    // text.push_str(" world");   // ERROR: can't change through a & reference
}
```

### Mutable references `&mut`

If you want to **change** the borrowed value, use `&mut`. Two things are needed:

1. The variable must be declared with `mut`.
2. You must write `&mut` both when you call and in the parameter type.

```rust
fn add_world(text: &mut String) {
    text.push_str(" world");
}

fn main() {
    let mut s = String::from("hello");
    add_world(&mut s);

    println!("{}", s);       // hello world
}
```

## 5. The borrowing rules

At any time, you can have **one** of these:

- **Any number** of immutable references (`&`), **or**
- **Exactly one** mutable reference (`&mut`).

You can't have both at the same time.

| Allowed?                          | Example                         |
| --------------------------------- | ------------------------------- |
| Many `&` at once                  | yes                             |
| One `&mut`                        | yes                             |
| Two `&mut` at once                | **no**                          |
| `&` and `&mut` at the same time   | **no**                          |

```rust
let mut s = String::from("hi");

let r1 = &s;
let r2 = &s;
println!("{} {}", r1, r2);   // OK: many & is fine
```

```rust
let mut s = String::from("hi");

let r1 = &mut s;
let r2 = &mut s;             // ERROR: second &mut at the same time
println!("{} {}", r1, r2);
```

```rust
let mut s = String::from("hi");

let r1 = &s;
let r2 = &mut s;             // ERROR: & and &mut at the same time
println!("{}", r1);
```

Why this rule? It stops two parts of your code from changing the same data at the same time. Rust finds this problem **when you compile**, before the program runs.

> A reference is only "alive" until its **last use**. After that, you can borrow again.
>
> ```rust
> let mut s = String::from("hi");
>
> let r1 = &s;
> println!("{}", r1);      // last use of r1
>
> let r2 = &mut s;         // OK: r1 is not used anymore
> r2.push_str("!");
> println!("{}", r2);
> ```

## 6. No dangling references

A reference must always point to something that still exists. Rust does not allow a reference to something that was dropped.

```rust
fn dangle() -> &String {          // ERROR
    let s = String::from("hi");
    &s                            // s is dropped here, so the reference would be invalid
}
```

The fix is to return the `String` itself (give ownership to the caller):

```rust
fn no_dangle() -> String {
    let s = String::from("hi");
    s
}
```

## Ownership vs borrowing

| Ownership (move)                     | Borrowing (`&` / `&mut`)               |
| ------------------------------------ | -------------------------------------- |
| You give the value away              | You only lend the value                |
| Old variable can't be used anymore   | Old variable can still be used         |
| New owner will drop it               | Original owner will drop it            |
| `print_it(s)`                        | `print_it(&s)`                         |

## Quick summary

- Each value has **one owner**. When the owner leaves its scope, the value is dropped.
- Assigning or passing a `String` **moves** it. The old variable can't be used.
- Simple types (`i32`, `f64`, `bool`, `char`) are **copied**, so they don't move.
- Use `.clone()` to make a real copy of a `String`.
- **Borrowing** with `&` lets you use a value without owning it.
- Use `&mut` (and a `mut` variable) to change a borrowed value.
- Rule: many `&` **or** one `&mut`, never both at the same time.
- A reference can never outlive the value it points to.