# Smart Pointers

## What is a pointer?

A **pointer** is a value that holds the **address** of some data in memory. The most common pointer in Rust is a **reference** (`&`). A reference only **borrows** data (see `ownership_borrowing.md`).

A **smart pointer** is a pointer that also has **extra abilities**. Most of the time, a smart pointer **owns** the data it points to.

| Pointer        | Owns the data? | Extra abilities                          |
| -------------- | -------------- | ---------------------------------------- |
| reference `&T` | no (borrows)   | none                                     |
| smart pointer  | usually yes    | cleans up by itself, counts owners, etc. |

You already use smart pointers: `String` and `Vec<T>` own data on the heap and free it for you when they go out of scope.

A smart pointer is usually a **struct** that implements two traits (see `traits.md`):

- **`Deref`**: lets you use the smart pointer like a normal reference.
- **`Drop`**: runs code when the smart pointer goes out of scope.

## The main smart pointers

| Type             | Idea                                           | Owners | Note                          |
| ---------------- | ---------------------------------------------- | ------ | ----------------------------- |
| `Box<T>`         | put a value on the **heap**                    | one    | the simplest one              |
| `Rc<T>`          | **share** a value with a count                 | many   | one thread (see `rc.md`)      |
| `Arc<T>`         | like `Rc`, but safe for threads                | many   | multi-thread                  |
| `RefCell<T>`     | change a value even through a shared reference | one    | rules checked at **run time** |
| `Rc<RefCell<T>>` | many owners, and all can change the value      | many   | one thread                    |
| `Weak<T>`        | a link that does **not** keep the value alive  | none   | avoids reference cycles       |

## 1. `Box<T>`

`Box<T>` stores a value on the **heap**. The box itself (a small pointer) stays on the stack.

```rust
fn main() {
    let b = Box::new(5);

    println!("{}", b);        // 5
    println!("{}", *b + 1);   // 6  (* gets the value inside)
}
```

When `b` goes out of scope, the box and its data are freed automatically.

### Stack and heap (short)

| Stack                             | Heap                                     |
| --------------------------------- | ---------------------------------------- |
| fast, fixed-size values           | for data whose size can change or is big |
| `i32`, `bool`, `char`, a pointer  | the data inside `String`, `Vec`, `Box`   |
| cleaned up when the function ends | cleaned up when the owner is dropped     |

### When do you use `Box`?

1. **A type whose size is not known at compile time** (recursive types).
2. **Moving big data** without copying it all (only the pointer moves).
3. **Trait objects**: `Box<dyn Trait>` (see `traits.md`).

### Recursive types

A type that contains itself has **infinite size**, so Rust refuses it:

```rust
enum List {
    Cons(i32, List),    // ERROR: recursive type has infinite size
    Nil,
}
```

A `Box` has a **fixed size** (just a pointer), so it fixes the problem:

```rust
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn main() {
    // the list 1 -> 2 -> end
    let list = Cons(1, Box::new(Cons(2, Box::new(Nil))));
}
```

### Trait objects

```rust
let animals: Vec<Box<dyn Animal>> = vec![
    Box::new(Dog { name: String::from("Rex") }),
    Box::new(Cat { name: String::from("Luna") }),
];
```

## 2. The `Deref` trait

`Deref` lets you use `*` on your type, so it acts like a reference.

```rust
let x = 5;
let r = &x;
let b = Box::new(x);

assert_eq!(5, *r);   // follow the reference
assert_eq!(5, *b);   // follow the box (same syntax)
```

### Your own smart pointer

```rust
use std::ops::Deref;

struct MyBox<T>(T);          // a tuple struct (see struct_impl_enum.md)

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &T {
        &self.0
    }
}

fn main() {
    let y = MyBox::new(5);
    assert_eq!(5, *y);       // *y is the same as *(y.deref())
}
```

### Deref coercion

Rust can **turn a reference to your type into a reference to the inner type** automatically. This happens when you pass it to a function.

```rust
fn hello(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    let m = MyBox::new(String::from("Rust"));

    hello(&m);   // &MyBox<String> -> &String -> &str
}
```

Rust applies `deref` as many times as needed. This is why you can pass `&String` where `&str` is expected.

## 3. The `Drop` trait

`Drop` lets you run code **when a value goes out of scope**. It is used to clean up (close a file, free memory, ...).

```rust
struct Noisy {
    name: String,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

fn main() {
    let _a = Noisy { name: String::from("a") };
    let _b = Noisy { name: String::from("b") };

    println!("end of main");
}
```

**Output:**

```text
end of main
dropping b
dropping a
```

- Values are dropped in **reverse order** of creation.
- Rust calls `drop` for you. You can't call `x.drop()` yourself.

### Drop early with `drop(x)`

To clean up before the end of the scope, use the function `drop`:

```rust
let a = Noisy { name: String::from("a") };
drop(a);                          // prints "dropping a" now
println!("after drop");
```

The value is **moved** into `drop`, so you can't use `a` after that (see `ownership_borrowing.md`).

## 4. `Rc<T>`: many owners

`Rc<T>` lets many variables own the same value. It counts the owners and frees the value when the count reaches 0.

```rust
use std::rc::Rc;

let a = Rc::new(String::from("hello"));
let b = Rc::clone(&a);

println!("{}", Rc::strong_count(&a));   // 2
```

Full details are in `rc.md`. Remember: `Rc` is for **one thread** only, and gives **read-only** access.

## 5. `RefCell<T>` and interior mutability

Normally the borrowing rules are checked **when compiling**:

- many `&`, **or** one `&mut`.

`RefCell<T>` checks the **same rules at run time**. This lets you change a value even when you only have a shared reference. This is called **interior mutability**.

```rust
use std::cell::RefCell;

fn main() {
    let cell = RefCell::new(vec![1, 2, 3]);

    cell.borrow_mut().push(4);        // change it

    println!("{:?}", cell.borrow());  // [1, 2, 3, 4]
}
```

If you break the rules, the program **panics** (it crashes):

```rust
let cell = RefCell::new(5);

let a = cell.borrow_mut();
let b = cell.borrow_mut();   // PANIC: already borrowed
```

### `Cell<T>`

`Cell<T>` is a simpler version for small `Copy` types. It copies values in and out (no borrowing):

```rust
use std::cell::Cell;

let c = Cell::new(5);
c.set(10);
println!("{}", c.get());   // 10
```

### `Rc<RefCell<T>>`: many owners that can all change the value

```rust
use std::cell::RefCell;
use std::rc::Rc;

let shared = Rc::new(RefCell::new(0));
let other = Rc::clone(&shared);

*other.borrow_mut() += 5;

println!("{}", shared.borrow());   // 5
```

## 6. `Weak<T>` and reference cycles

If two `Rc` values point to each other, the count never reaches 0, so the memory is **never freed**. This is a **memory leak** (it is "safe" in Rust, but still a bug).

A `Weak<T>` link does **not** count as an owner:

```rust
use std::rc::Rc;

let a = Rc::new(5);
let w = Rc::downgrade(&a);          // create a Weak

println!("{:?}", w.upgrade());      // Some(5)
drop(a);
println!("{:?}", w.upgrade());      // None (the value is gone)
```

Use `Weak` for "backwards" links, such as a child pointing to its parent.

## 7. `Arc<T>` and `Mutex<T>` (for threads)

- `Arc<T>` is `Rc<T>` made safe for **many threads**. (A = atomic.)
- `Mutex<T>` lets only **one thread at a time** change the value.

They are often used together as `Arc<Mutex<T>>`. This is the thread version of `Rc<RefCell<T>>`. You will meet it again when you learn threads.

## Which one do I use?

| I want...                                          | Use              |
| -------------------------------------------------- | ---------------- |
| to put one value on the heap                       | `Box<T>`         |
| a recursive type, or a list of mixed trait objects | `Box<T>`         |
| many owners, read only, one thread                 | `Rc<T>`          |
| many owners, and changes allowed, one thread       | `Rc<RefCell<T>>` |
| to change a value through a shared reference       | `RefCell<T>`     |
| a parent link that must not keep the value alive   | `Weak<T>`        |
| many owners across threads                         | `Arc<T>`         |
| many threads that change a value                   | `Arc<Mutex<T>>`  |

## Quick summary

- A **smart pointer** points to data and has **extra abilities**. It usually **owns** the data.
- `Box<T>`: data on the heap, one owner. Needed for recursive types and `Box<dyn Trait>`.
- `Deref` makes `*` work. **Deref coercion** turns `&MyBox<String>` into `&str` automatically.
- `Drop` runs cleanup code when a value goes out of scope. Values drop in **reverse order**.
- `Rc<T>`: many owners with a count. `RefCell<T>`: borrowing rules checked at **run time**.
- `Rc<RefCell<T>>`: many owners, and the value can change.
- `Weak<T>`: avoids reference cycles.
- `Arc<T>` and `Mutex<T>` are the thread-safe tools.
