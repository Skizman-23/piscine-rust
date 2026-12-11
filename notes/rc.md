# Rc (Reference Counted)

`Rc` lets **many owners share one value**.

Normally in Rust, a value has **one owner** (see `ownership_borrowing.md`). With `Rc<T>`, many variables can own the same value. Rust keeps a **count** of how many owners there are. When the count reaches **0**, the value is dropped.

`Rc` means **R**eference **c**ounted.

## Cheat sheet

| Task    | Code                      | What it does                                   |
| ------- | ------------------------- | ---------------------------------------------- |
| Create  | `Rc::new(value)`          | put a value inside an `Rc`                     |
| Share   | `Rc::clone(&a)`           | make another owner (count + 1)                 |
| Modify  | `Rc<RefCell<T>>`          | allows changing the shared value               |
| Compare | `Rc::ptr_eq(&a, &b)`      | `true` if both point to the **same** value     |
| Count   | `Rc::strong_count(&a)`    | how many owners there are now                  |

Import it first:

```rust
use std::rc::Rc;
```

## 1. Create: `Rc::new`

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hello"));
    println!("{}", a);   // hello
}
```

You can use `a` like a normal reference to the `String`. It prints, and you can call methods like `a.len()`.

## 2. Share: `Rc::clone`

`Rc::clone(&a)` creates **another owner** of the same value.

```rust
let a = Rc::new(String::from("hello"));
let b = Rc::clone(&a);     // b and a share the same String
```

Important:

- It does **not** copy the data. It only adds **1 to the count**. So it is very cheap.
- This is different from `String::clone()`, which makes a real copy (see `ownership_borrowing.md`).
- You can also write `a.clone()`. It does the same for an `Rc`. Many Rust programmers write `Rc::clone(&a)` so it is clear it is the cheap kind.

## 3. Count: `Rc::strong_count`

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("hello"));
    println!("count = {}", Rc::strong_count(&a));   // 1

    let b = Rc::clone(&a);
    println!("count = {}", Rc::strong_count(&a));   // 2

    {
        let c = Rc::clone(&a);
        println!("count = {}", Rc::strong_count(&c)); // 3
    } // c goes out of scope, count goes down

    println!("count = {}", Rc::strong_count(&a));   // 2
    println!("{} {}", a, b);                        // hello hello
}
```

- Each `Rc::clone` adds 1.
- When an owner goes **out of scope** (or you call `drop`), the count goes down by 1.
- At **0**, the value is freed.

## 4. Why use `Rc`?

Use `Rc` when **several parts of your program need to own the same data**, and you don't know which one will finish last.

```rust
use std::rc::Rc;

struct Config {
    name: String,
}

struct Window {
    config: Rc<Config>,
}

struct Button {
    config: Rc<Config>,
}

fn main() {
    let config = Rc::new(Config { name: String::from("dark mode") });

    let window = Window { config: Rc::clone(&config) };
    let button = Button { config: Rc::clone(&config) };

    println!("{}", window.config.name);          // dark mode
    println!("{}", button.config.name);          // dark mode
    println!("{}", Rc::strong_count(&config));   // 3
}
```

Other common uses: trees and graphs, where one node can have many owners.

## 5. Modify: `Rc<RefCell<T>>`

`Rc<T>` only gives **read-only** access. You can't change the value inside:

```rust
let a = Rc::new(5);
// *a = 10;     // ERROR: cannot change a value inside an Rc
```

To change it, put a `RefCell` inside the `Rc`: `Rc<RefCell<T>>`.

- `Rc` = many owners.
- `RefCell` = allows changing the value, even through a shared reference. This is called **interior mutability**.

```rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    let shared = Rc::new(RefCell::new(vec![1, 2, 3]));
    let other = Rc::clone(&shared);

    other.borrow_mut().push(4);          // change through `other`

    println!("{:?}", shared.borrow());   // [1, 2, 3, 4]
}
```

| Method          | What it does                          |
| --------------- | ------------------------------------- |
| `.borrow()`     | read the value (like `&`)             |
| `.borrow_mut()` | change the value (like `&mut`)        |

`RefCell` checks the borrowing rules **while the program runs**, not when compiling. If you break them, the program **panics** (crashes):

```rust
let cell = RefCell::new(5);

let r1 = cell.borrow_mut();
let r2 = cell.borrow_mut();   // PANIC: already borrowed mutably
```

The rule is the same as before: many readers **or** one writer, never both at once.

## 6. Compare: `Rc::ptr_eq`

There are two ways to compare:

| Compare           | Code                  | Question it answers                        |
| ----------------- | --------------------- | ------------------------------------------ |
| by **value**      | `a == c`              | do they hold **equal values**?             |
| by **pointer**    | `Rc::ptr_eq(&a, &c)`  | are they the **very same** value in memory? |

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(5);
    let b = Rc::clone(&a);    // same value as a
    let c = Rc::new(5);       // a new, separate value

    println!("{}", a == c);                 // true  (both hold 5)
    println!("{}", Rc::ptr_eq(&a, &b));     // true  (same one)
    println!("{}", Rc::ptr_eq(&a, &c));     // false (different)
}
```

## 7. Extra: `Weak` (to avoid cycles)

If two `Rc` values point to each other, the count never reaches 0, and the memory is **never freed**. This is a **reference cycle** (a memory leak).

A **`Weak`** reference does **not** keep the value alive. Use it for links that go "backwards", like a child pointing to its parent.

```rust
use std::rc::Rc;

fn main() {
    let a = Rc::new(5);
    let w = Rc::downgrade(&a);            // make a Weak from the Rc

    println!("{:?}", w.upgrade());        // Some(5)  (still alive)

    drop(a);                              // the last owner is gone

    println!("{:?}", w.upgrade());        // None     (value is dropped)
}
```

| Method                  | What it does                                      |
| ----------------------- | ------------------------------------------------- |
| `Rc::downgrade(&a)`     | create a `Weak` from an `Rc`                      |
| `weak.upgrade()`        | try to get an `Rc` back: `Some(rc)` or `None`     |
| `Rc::weak_count(&a)`    | how many `Weak` references there are              |

## 8. More useful functions

| Code                       | What it does                                                         |
| -------------------------- | -------------------------------------------------------------------- |
| `Rc::get_mut(&mut a)`      | `Some(&mut T)` if `a` is the **only** owner, otherwise `None`        |
| `Rc::try_unwrap(a)`        | `Ok(value)` if `a` is the only owner, otherwise `Err(a)`             |

## Rc vs other tools

| Type             | Owners        | Can change the value?          | Thread-safe? |
| ---------------- | ------------- | ------------------------------ | ------------ |
| `Box<T>`         | one           | yes (if `mut`)                 | depends on `T` |
| `Rc<T>`          | **many**      | no                             | **no**       |
| `Rc<RefCell<T>>` | **many**      | **yes** (checked at run time)  | **no**       |
| `Arc<T>`         | many          | no                             | **yes**      |

- `Rc` is only for **one thread**. If you need to share across threads, use `Arc` (the thread-safe version).
- The rules for `Rc` are checked by the compiler, so you can't use it across threads by mistake.

## Common mistakes

- Trying to change a value inside a plain `Rc<T>`. Use `Rc<RefCell<T>>`.
- Calling `borrow_mut()` twice at the same time. The program will panic.
- Making a reference cycle with `Rc`. Use `Weak` for one of the links.
- Using `Rc` in threads. Use `Arc` instead.

## Quick summary

- `Rc` = **many owners** for one value, with a **count**.
- `Rc::new(value)` creates it.
- `Rc::clone(&a)` adds an owner. It only adds 1 to the count, and does not copy the data.
- `Rc::strong_count(&a)` shows the number of owners. At 0, the value is dropped.
- `Rc<T>` is **read-only**. Use `Rc<RefCell<T>>` to change the value.
- `Rc::ptr_eq(&a, &b)` checks if two `Rc` point to the **same** value. `==` compares the **contents**.
- Use `Weak` to avoid reference cycles.
- `Rc` is for one thread. Use `Arc` for many threads.