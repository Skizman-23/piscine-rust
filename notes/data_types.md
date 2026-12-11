# Data Types in Rust

A **data type** tells Rust what kind of value a variable holds: a number, a true/false, a letter, and so on.

Rust is a **statically typed** language. This means Rust must know the type of every variable when the program is compiled.

## Example

```rust
pub fn types() {
    let age: i32 = 20;
    let height: f64 = 1.82;
    let is_student: bool = true;
    let letter: char = 'H';

    println!("{}", age);
    println!("{}", height);
    println!("{}", is_student);
    println!("{}", letter);
}
```

**Output:**

```text
20
1.82
true
H
```

### How to read a line

```rust
let age: i32 = 20;
```

| Part    | Meaning                     |
| ------- | --------------------------- |
| `let`   | create a new variable       |
| `age`   | the name of the variable    |
| `: i32` | the type (a 32-bit integer) |
| `= 20`  | the value                   |

## The types in this example

| Type   | What it stores       | Example value |
| ------ | -------------------- | ------------- |
| `i32`  | whole numbers        | `20`, `-5`    |
| `f64`  | decimal numbers      | `1.82`        |
| `bool` | true or false        | `true`        |
| `char` | one single character | `'H'`         |

### 1. Integer: `i32`

- Stores **whole numbers** (no decimal point).
- `i` means it can be **negative or positive** (signed).
- `32` means it uses 32 bits of memory.

Other integer types:

| Signed (can be negative) | Unsigned (only 0 and up) | Size    |
| ------------------------ | ------------------------ | ------- |
| `i8`                     | `u8`                     | 8 bits  |
| `i16`                    | `u16`                    | 16 bits |
| `i32`                    | `u32`                    | 32 bits |
| `i64`                    | `u64`                    | 64 bits |

Bigger size means bigger numbers can be stored. If you don't know which to use, `i32` is the default.

```rust
let a: u8 = 255;   // biggest value for u8
let b: i8 = -128;  // smallest value for i8
```

### 2. Float: `f64`

- Stores numbers **with a decimal point**.
- `f64` is the default and is more exact than `f32`.

```rust
let pi: f64 = 3.14159;
let small: f32 = 2.5;
```

### 3. Boolean: `bool`

- Only two possible values: `true` or `false`.
- Often used in `if` conditions.

```rust
let is_student: bool = true;

if is_student {
    println!("You are a student");
}
```

### 4. Character: `char`

- Stores **one single character**.
- Use **single quotes**: `'H'`.
- It can also hold emojis and letters from other languages.

```rust
let letter: char = 'H';
let heart: char = '❤';
```

> Careful: `'H'` is a `char`, but `"H"` (double quotes) is a string, which is a different type.

## Strings: `&str` and `String`

Rust has two main string types. They look similar, but they are not the same.

### `&str` (string slice)

- Text written directly in your code, like `"hello"`, is a `&str`.
- It is **read-only**: you cannot change it or make it longer.
- It is **borrowed**: it points to text that lives somewhere else (for example, inside your program).
- It has a fixed size that is known when the program is compiled.
- you cant add into varible somthing you can just change all value or get

```rust
let name: &str = "Ahmed";
println!("{}", name);
```

### `String`

- A text type that **owns** its data.
- It is **growable**: you can add more text to it.
- Its data is stored on the **heap**, so its size can change while the program runs.
-you can change and add somthing into it

```rust
let mut name: String = String::from("Ahmed");
name.push_str(" Ali");   // add text at the end
println!("{}", name);    // Ahmed Ali
```

### What is `String::from()`?

`String::from("hello")` creates a `String` from a `&str`. It makes a **copy** of the text and puts it in a `String` that you own.

These two lines do the same thing:

```rust
let a = String::from("hello");
let b = "hello".to_string();
```

### Difference between `&str` and `String`

| Feature            | `&str`                           | `String`                         |
| ------------------ | -------------------------------- | -------------------------------- |
| Can you change it? | No (read-only)                   | Yes (if the variable is `mut`)   |
| Owner              | Borrowed (someone else owns it)  | Owned (the variable owns it)     |
| Size               | Fixed                            | Can grow or shrink               |
| Where is data?     | Inside the program (or borrowed) | On the heap                      |
| How to create      | `"hello"`                        | `String::from("hello")`          |
| When to use        | Just reading or showing text     | When you need to change the text |

### Converting between them

```rust
let s: String = String::from("hello");

let slice: &str = &s;           // String -> &str (borrow it)
let owned: String = slice.to_string(); // &str -> String (copy it)
```

> Tip: when a function only needs to **read** text, use `&str` as the parameter type. It accepts both `"hello"` and `&my_string`.

```rust
fn greet(name: &str) {
    println!("Hello, {}", name);
}

fn main() {
    greet("Sara");                       // &str
    greet(&String::from("Omar"));        // &String works too
}
```

## What is the default in Rust?

| Situation                  | Default                       |
| -------------------------- | ----------------------------- |
| Whole number like `5`      | `i32`                         |
| Decimal number like `1.5`  | `f64`                         |
| Text in quotes like `"hi"` | `&str` (not `String`)         |
| Variable (`let x = 5;`)    | **Immutable** (cannot change) |

## Mutability: `mut`

In Rust, variables are **immutable by default**. After you give a value, you cannot change it.

```rust
let x = 5;
x = 6; // ERROR: cannot assign twice to immutable variable
```

To allow changes, add `mut` (short for _mutable_):

```rust
let mut x = 5;
println!("{}", x); // 5
x = 6;
println!("{}", x); // 6
```

Rules to remember:

- `mut` lets you change the **value**, but not the **type**.
- You need `mut` for changing a `String` too (like `push_str`).

```rust
let mut age: i32 = 20;
age = 21;              // OK, same type
// age = "twenty";     // ERROR: i32 can't become a &str
```

Why is Rust like this? It makes your code safer, because you can see which variables can change and which cannot.

## Type inference

Rust can often guess the type, so writing it is optional:

```rust
let age = 20;        // Rust guesses i32
let height = 1.82;   // Rust guesses f64
let is_student = true;  // bool
let letter = 'H';    // char
```

Writing the type yourself is still good for learning and for clear code.

## About `println!`

```rust
println!("{}", age);
```

- `println!` prints text and then goes to a new line.
- `{}` is a **placeholder**. Rust puts the value of `age` there.

You can also put the variable inside the text:

```rust
println!("I am {} years old", age);
println!("I am {age} years old"); // newer style
```

## Running the example from `main.rs`

The function `types` is in another file, so we import it as a module (see `import_modul.md`).

If the file is named `datatypes.rs`:

```rust
mod datatypes;

fn main() {
    datatypes::types();
}
```

## Quick summary

- Every variable in Rust has a type.
- `i32`: whole numbers. `f64`: decimal numbers. `bool`: true/false. `char`: one character.
- Rust can guess the type, but you can write it with `: type`.
- Use `{}` in `println!` to print values.
- `&str` is read-only text (the default for `"text"`). `String` is owned text that can grow.
- `String::from("hi")` turns a `&str` into a `String`.
- Variables are immutable by default. Use `let mut` to allow changes.