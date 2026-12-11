# Struct and Enum in Rust

Rust has two main ways to create **your own types**:

- **`struct`**: groups several values together. It means "this **and** this **and** this".
- **`enum`**: a value that is **one of** several choices. It means "this **or** this **or** this".

## 1. Struct

A **struct** groups related values into one type. Each value has a name and is called a **field**.

### Example

```rust
struct User {
    name: String,
    age: i32,
    active: bool,
}

pub fn structs() {
    let user = User {
        name: String::from("Ahmed"),
        age: 20,
        active: true,
    };

    println!("{}", user.name);    // Ahmed
    println!("{}", user.age);     // 20
    println!("{}", user.active);  // true
}
```

**Output:**

```text
Ahmed
20
true
```

### How to read it

```rust
struct User {
    name: String,
    age: i32,
}
```

| Part           | Meaning                                |
| -------------- | -------------------------------------- |
| `struct`       | keyword to create a struct             |
| `User`         | the name of the type (use `CamelCase`) |
| `name: String` | a field: a name and a type             |
| `,`            | fields are separated by a comma        |

To create a value (an **instance**), write the name and give a value to **every** field: `User { name: ..., age: ... }`.

To read a field, use a dot: `user.name`.

### Changing a field

The whole instance must be `mut`. You cannot make only one field `mut`.

```rust
let mut user = User {
    name: String::from("Ahmed"),
    age: 20,
    active: true,
};

user.age = 21;   // OK, because user is mut
```

```rust
let user = User { /* ... */ };
// user.age = 21;   // ERROR: user is not mut
```

### Field init shorthand

If a variable has the **same name** as the field, you can write it only once.

```rust
fn new_user(name: String, age: i32) -> User {
    User {
        name,         // same as name: name
        age,          // same as age: age
        active: true,
    }
}
```

### Struct update syntax `..`

Create a new instance and take the other fields from an old one.

```rust
let user1 = User {
    name: String::from("Ahmed"),
    age: 20,
    active: true,
};

let user2 = User {
    name: String::from("Sara"),
    ..user1               // age and active come from user1
};

println!("{} {}", user2.name, user2.age);   // Sara 20
```

> Careful: if the copied fields include a `String` (not `Copy`), they are **moved** out of `user1`, and you cannot use `user1` fully after. Here only `age` and `active` are copied, so `user1` still works.

### Why `String` and not `&str`?

In a struct, use `String` so the struct **owns** its text. With `&str` you need lifetimes, which is a more advanced topic. For now: use `String` in structs.

### Tuple struct

A struct where the fields have **no names**, only positions.

```rust
struct Color(i32, i32, i32);

let red = Color(255, 0, 0);
println!("{}", red.0);   // 255
println!("{}", red.1);   // 0
```

Use `.0`, `.1`, `.2` to get the fields.

### Methods: `impl`

A **method** is a function that belongs to a struct. You write it inside an `impl` block.

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // associated function (no self): called with ::
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }

    // method: reads the struct
    fn area(&self) -> u32 {
        self.width * self.height
    }

    // method: changes the struct
    fn grow(&mut self, n: u32) {
        self.width += n;
        self.height += n;
    }
}

fn main() {
    let mut r = Rectangle::new(3, 4);

    println!("{}", r.area());   // 12

    r.grow(1);
    println!("{}", r.area());   // 20  (4 x 5)
}
```

| Part             | Meaning                                                             |
| ---------------- | ------------------------------------------------------------------- |
| `impl Rectangle` | the functions inside belong to `Rectangle`                          |
| `Self`           | short name for the type itself (`Rectangle`)                        |
| `&self`          | the method **reads** the instance (it borrows it)                   |
| `&mut self`      | the method can **change** the instance (the variable must be `mut`) |
| no `self`        | an **associated function**, called like `Rectangle::new(3, 4)`      |

- Methods are called with a dot: `r.area()`.
- Associated functions are called with `::`: `Rectangle::new(3, 4)`.
- `new` is not a keyword. It is just a common name for a function that creates an instance.

### Printing a struct: `Debug`

A struct cannot be printed with `{}`. Add `#[derive(Debug)]` and use `{:?}`.

```rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    let r = Rectangle { width: 3, height: 4 };

    println!("{:?}", r);    // Rectangle { width: 3, height: 4 }
    println!("{:#?}", r);   // pretty print, one field per line
}
```

**Output:**

```text
Rectangle { width: 3, height: 4 }
Rectangle {
    width: 3,
    height: 4,
}
```

## 2. Enum

An **enum** (enumeration) is a type that can be **only one** of a fixed list of values. Each value is called a **variant**.

### Example

```rust
#[derive(Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

pub fn enums() {
    let d = Direction::Up;

    println!("{:?}", d);   // Up
}
```

**Output:**

```text
Up
```

### How to read it

```rust
enum Direction {
    Up,
    Down,
}
```

| Part            | Meaning                                   |
| --------------- | ----------------------------------------- |
| `enum`          | keyword to create an enum                 |
| `Direction`     | the name of the type (use `CamelCase`)    |
| `Up`, `Down`    | the variants (also `CamelCase`)           |
| `Direction::Up` | how to use a variant: `EnumName::Variant` |

A variable of type `Direction` can be `Up`, `Down`, `Left` or `Right`, and **nothing else**.

### Using an enum with `match`

`match` is the best way to use an enum. Rust checks that you handle **every** variant.

```rust
fn describe(d: Direction) -> &'static str {
    match d {
        Direction::Up => "going up",
        Direction::Down => "going down",
        Direction::Left => "going left",
        Direction::Right => "going right",
    }
}

fn main() {
    println!("{}", describe(Direction::Left));   // going left
}
```

If you forget one variant, Rust gives an **error**. This is good: when you add a new variant later, Rust shows you every `match` that needs an update.

Use `_` to mean "everything else":

```rust
fn is_vertical(d: Direction) -> bool {
    match d {
        Direction::Up | Direction::Down => true,   // | means "or"
        _ => false,                                // all other variants
    }
}
```

### Enum with data

This is the big power of Rust enums: each variant can **hold data**, and each variant can hold different data.

```rust
enum Message {
    Quit,                       // no data
    Move { x: i32, y: i32 },    // named fields (like a struct)
    Write(String),              // one value
    Color(i32, i32, i32),       // three values
}

fn main() {
    let msg = Message::Move { x: 10, y: 20 };

    match msg {
        Message::Quit => println!("quit"),
        Message::Move { x, y } => println!("move to {} {}", x, y),
        Message::Write(text) => println!("text: {}", text),
        Message::Color(r, g, b) => println!("color: {} {} {}", r, g, b),
    }
}
```

**Output:**

```text
move to 10 20
```

In the `match`, the data inside the variant is given to variables (`x`, `y`, `text`, `r`, `g`, `b`) so you can use it.

### Methods on an enum

Enums can have `impl` blocks too.

```rust
impl Message {
    fn show(&self) {
        match self {
            Message::Quit => println!("quit"),
            Message::Move { x, y } => println!("move to {} {}", x, y),
            Message::Write(text) => println!("text: {}", text),
            Message::Color(r, g, b) => println!("color: {} {} {}", r, g, b),
        }
    }
}

fn main() {
    let msg = Message::Write(String::from("hello"));
    msg.show();   // text: hello
}
```

### You already know two enums

`Option` and `Result` are enums from the standard library (see `option_result.md`):

```rust
enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

Both have variants that hold data: `Some(5)` holds a `5`, `Err(e)` holds an error.

## 3. Struct and enum together

You can use an enum as the type of a struct field.

```rust
#[derive(Debug)]
enum Direction {
    Up,
    Down,
}

#[derive(Debug)]
struct Player {
    name: String,
    direction: Direction,
}

fn main() {
    let p = Player {
        name: String::from("Ahmed"),
        direction: Direction::Up,
    };

    println!("{:?}", p);   // Player { name: "Ahmed", direction: Up }
}
```

## Struct vs Enum

| Feature   | `struct`                          | `enum`                        |
| --------- | --------------------------------- | ----------------------------- |
| Meaning   | this **and** this **and** this    | this **or** this **or** this  |
| Values    | all fields exist at the same time | only one variant at a time    |
| Create    | `User { name, age }`              | `Direction::Up`               |
| Read data | with a dot: `user.name`           | with `match` or `if let`      |
| Example   | a user has a name **and** an age  | a direction is up **or** down |

## Careful

- When you create a struct, you must give a value to **every** field.
- Only the **whole** struct can be `mut`, not a single field.
- Use `String` (not `&str`) for text fields while you are learning.
- A struct or enum cannot be printed with `{}`. Add `#[derive(Debug)]` and use `{:?}`.
- Write the variant with its enum name: `Direction::Up`, not just `Up`.
- A `match` on an enum must cover all variants (or use `_`).

## Quick summary

- `struct` groups named fields: `struct User { name: String, age: i32 }`.
- Create it with `User { name, age }` and read with `user.name`.
- Use `let mut` to change a field.
- `impl` adds methods. `&self` reads, `&mut self` changes. No `self` makes an associated function like `new`.
- `#[derive(Debug)]` lets you print with `{:?}`.
- A tuple struct has no field names: `Color(255, 0, 0)`, use `.0`, `.1`, `.2`.
- `enum` is a value that is one of several variants: `Direction::Up`.
- Use `match` with enums. Rust checks that you cover every variant.
- Enum variants can hold data: `Write(String)`, `Move { x: i32, y: i32 }`.
- `Option` and `Result` are enums.
