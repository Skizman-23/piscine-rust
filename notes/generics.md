# Generics

**Generics** let you write code **once** and use it with **many types**.

Instead of writing a function for `i32`, another for `char`, and another for `f64`, you write one function for "some type `T`". Rust fills in the real type when you use it.

Think of `T` as an **empty slot** or a **placeholder for a type**.

> Source: [The Rust Book: Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)

## The problem: repeated code

These two functions do the same thing. Only the types are different:

```rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn largest_char(list: &[char]) -> &char {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}
```

Generics remove this repetition.

## 1. Generic functions

Put the type placeholder in `< >` after the function name. Then use it where you would write a type.

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    let chars = vec!['y', 'm', 'a', 'q'];

    println!("{}", largest(&numbers));   // 100
    println!("{}", largest(&chars));     // y
}
```

How to read the first line:

```rust
fn largest<T: PartialOrd>(list: &[T]) -> &T
```

| Part            | Meaning                                                          |
| --------------- | ---------------------------------------------------------------- |
| `<T ...>`       | "this function is generic over a type called `T`"                |
| `list: &[T]`    | `list` is a slice (a view of a list) of values of type `T`       |
| `-> &T`         | returns a reference to one value of type `T`                     |
| `T: PartialOrd` | `T` can only be a type that can be compared with `>` and `<`     |

### Why do we need `: PartialOrd`?

Without it, Rust refuses to compile:

```rust
fn largest<T>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {   // ERROR: cannot compare values of type T
            largest = item;
        }
    }
    largest
}
```

`T` could be **any** type, and not every type can be compared (a `Dog` struct can't use `>`). So we add a **trait bound**: `T: PartialOrd` says "`T` must implement the `PartialOrd` trait" (see `traits.md`).

- `<T>` means "any type".
- `<T: SomeTrait>` means "any type that implements `SomeTrait`".
- For more than one trait, join them with `+`: `<T: PartialOrd + Copy>`.

### Naming

- `T` (short for *type*) is the usual name. Others are `U`, `V`, `E` (error), `K` (key), and so on.
- Type names use UpperCamelCase, and they are usually very short.

## 2. Generic structs

Add the placeholder after the struct name, then use it for the fields.

```rust
struct Point<T> {
    x: T,
    y: T,
}

fn main() {
    let int_point = Point { x: 5, y: 10 };       // T is i32
    let float_point = Point { x: 1.0, y: 4.0 }; // T is f64
}
```

Both `x` and `y` use the **same** `T`, so they must have the **same type**:

```rust
let bad = Point { x: 5, y: 4.0 };   // ERROR: x is an integer, y is a float
```

### Two or more type parameters

Use `T` and `U` if the fields can have different types:

```rust
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let a = Point { x: 5, y: 10 };      // both integers
    let b = Point { x: 5, y: 4.0 };     // integer and float
}
```

You can use as many as you want, but too many make code hard to read. If you need a lot, it is a sign to split your code into smaller pieces.

## 3. Generic enums

Enums can be generic too. You have already used two of them (see `struct_impl_enum.md`):

```rust
enum Option<T> {
    Some(T),     // holds a value of type T
    None,        // holds nothing
}

enum Result<T, E> {
    Ok(T),       // success, holds a T
    Err(E),      // failure, holds an E
}
```

- `Option<i32>`, `Option<String>`, `Option<char>` all use the same definition.
- `Result<T, E>` has two placeholders: one for the success value and one for the error.

```rust
let a: Option<i32> = Some(5);
let b: Option<String> = Some(String::from("hi"));
let c: Result<i32, String> = Ok(10);
```

## 4. Generic methods

When you write `impl` for a generic type, you must **declare `T` after `impl`** too.

```rust
struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

fn main() {
    let p = Point { x: 5, y: 10 };
    println!("{}", p.x());   // 5
}
```

- `impl<T>` says "`T` is a generic placeholder here".
- `Point<T>` says "this is for a `Point` of any type".
- Without `impl<T>`, Rust would think `T` is a real type named `T`.

### Methods for one specific type only

If you write a real type after `impl` (and no placeholder), the methods exist **only** for that type:

```rust
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

fn main() {
    let p: Point<f32> = Point { x: 3.0, y: 4.0 };
    println!("{}", p.distance_from_origin());   // 5
}
```

A `Point<i32>` does **not** have `distance_from_origin`. Only `Point<f32>` does.

### Method with its own generic types

A method can have placeholders that are different from the struct's.

```rust
struct Point<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> Point<X1, Y1> {
    fn mixup<X2, Y2>(self, other: Point<X2, Y2>) -> Point<X1, Y2> {
        Point {
            x: self.x,       // x from self
            y: other.y,      // y from the other point
        }
    }
}

fn main() {
    let p1 = Point { x: 5, y: 10.4 };
    let p2 = Point { x: "Hello", y: 'c' };

    let p3 = p1.mixup(p2);

    println!("p3.x = {}, p3.y = {}", p3.x, p3.y);   // p3.x = 5, p3.y = c
}
```

| Where it is declared | Placeholders | Why                                      |
| -------------------- | ------------ | ---------------------------------------- |
| after `impl`         | `X1`, `Y1`   | they belong to the **struct**            |
| after `fn mixup`     | `X2`, `Y2`   | they belong only to **this method**      |

## 5. Is it slow? No

Generics have **no cost while the program runs**.

Rust uses **monomorphization**. This long word means: at compile time, the compiler looks at every type you use, and **writes a separate specific version** of the generic code for each one.

```rust
let integer = Some(5);     // Option<i32>
let float = Some(5.0);     // Option<f64>
```

The compiler turns this into something like:

```rust
enum Option_i32 {
    Some(i32),
    None,
}

enum Option_f64 {
    Some(f64),
    None,
}

let integer = Option_i32::Some(5);
let float = Option_f64::Some(5.0);
```

(The compiler uses different internal names. This is only to show the idea.)

So the final program is as fast as if you had written each version by hand. The trade-off is that the compiled program can get a little bigger, because there is one copy per type.

## Quick summary

| Where           | Syntax                          | Example                          |
| --------------- | ------------------------------- | -------------------------------- |
| function        | `fn name<T>(x: T)`              | `fn largest<T>(list: &[T])`      |
| struct          | `struct Name<T> { ... }`        | `struct Point<T> { x: T, y: T }` |
| enum            | `enum Name<T> { ... }`          | `Option<T>`, `Result<T, E>`      |
| methods         | `impl<T> Name<T> { ... }`       | `impl<T> Point<T> { ... }`       |
| one type only   | `impl Name<f32> { ... }`        | `impl Point<f32> { ... }`        |
| with a limit    | `<T: Trait>`                    | `<T: PartialOrd>`                |

- Generics let you write **one definition** for **many types**.
- `T` is a placeholder for a type. Declare it in `< >` before you use it.
- A type with one `T` needs all those fields to be the **same** type. Use `T` and `U` for different types.
- After `impl`, you must write `impl<T>` for generic methods.
- Use a **trait bound** (`T: PartialOrd`) when the code needs `T` to have some ability.
- Generics are **free at run time**, because of monomorphization.