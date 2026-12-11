# Struct, Impl, and Enum

These three tools let you create **your own types**.

| Tool     | What it does                                                  |
| -------- | ------------------------------------------------------------- |
| `struct` | groups **several values together** (one thing has many parts) |
| `impl`   | adds **functions** (methods) to a struct or enum              |
| `enum`   | lists **choices**: a value can be only **one** of them        |

Short way to remember:

- `struct` = **AND**: a person has a name **and** an age **and** ...
- `enum` = **OR**: a light is red **or** yellow **or** green.

## 1. Struct

A **struct** puts related data in one type. Each piece of data is called a **field** and has a name and a type.

```rust
struct Person {
    name: String,
    age: i32,
    is_student: bool,
}
```

### Create a value (an instance)

```rust
fn main() {
    let person = Person {
        name: String::from("Ali"),
        age: 20,
        is_student: true,
    };

    println!("{}", person.name);   // Ali
    println!("{}", person.age);    // 20
}
```

- Give a value to **every** field.
- The order of the fields does not matter.
- Use a dot `.` to read a field: `person.name`.

### Change a field

The whole variable must be `mut` (see `data_types.md`). You can't make only one field `mut`.

```rust
let mut person = Person {
    name: String::from("Ali"),
    age: 20,
    is_student: true,
};

person.age = 21;   // OK because person is mut
```

### Shortcut when names are the same

If a variable has the same name as the field, you can write it once:

```rust
let name = String::from("Sara");
let age = 22;

let person = Person {
    name,            // same as name: name
    age,             // same as age: age
    is_student: false,
};
```

### Print a struct

To print a struct with `{:?}`, add `#[derive(Debug)]` above it:

```rust
#[derive(Debug)]
struct Person {
    name: String,
    age: i32,
}

fn main() {
    let p = Person { name: String::from("Ali"), age: 20 };

    println!("{:?}", p);    // Person { name: "Ali", age: 20 }
    println!("{:#?}", p);   // same, but on many lines (easier to read)
}
```

### Other kinds of struct

**Tuple struct:** fields have no names, only positions.

```rust
struct Point(i32, i32);

let p = Point(3, 4);
println!("{} {}", p.0, p.1);   // 3 4
```

**Unit struct:** no fields at all. It is rarely used at the start.

```rust
struct Marker;
```

## 2. Impl

`impl` (short for _implementation_) is where you write **functions that belong to a type**.

```rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

fn main() {
    let r = Rectangle { width: 3, height: 4 };
    println!("{}", r.area());   // 12
}
```

### Methods and `self`

A **method** is a function inside `impl` whose **first parameter is `self`**. You call it with a dot: `r.area()`.

`self` is the value the method is called on. There are three common forms:

| Form        | Meaning                                | Use when...                     |
| ----------- | -------------------------------------- | ------------------------------- |
| `&self`     | borrow it (read-only)                  | you only **read** the data      |
| `&mut self` | borrow it and be able to **change** it | you want to **change** the data |
| `self`      | take **ownership** (value is moved)    | you want to use up the value    |

Most of the time you will use `&self` (see `ownership_borrowing.md`).

```rust
impl Rectangle {
    fn area(&self) -> u32 {          // read only
        self.width * self.height
    }

    fn double_size(&mut self) {      // changes the data
        self.width *= 2;
        self.height *= 2;
    }
}

fn main() {
    let mut r = Rectangle { width: 3, height: 4 };

    r.double_size();
    println!("{}", r.area());        // 48
}
```

The variable must be `mut` to call a `&mut self` method.

### Associated functions (no `self`)

A function in `impl` **without `self`** is called an **associated function**. You call it with `::` instead of a dot. It is often used to create a new value, and it is usually named `new`.

```rust
impl Rectangle {
    fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

fn main() {
    let r = Rectangle::new(3, 4);    // :: not .
    println!("{}", r.area());         // 12
}
```

- `Self` (capital S) means "this type", here `Rectangle`.
- `String::from("hi")` that you already use is an associated function too.

| Kind                | Has `self`? | How to call        |
| ------------------- | ----------- | ------------------ |
| Method              | yes         | `value.method()`   |
| Associated function | no          | `Type::function()` |

You can have more than one `impl` block for the same type, but one is normally enough.

## 3. Enum

An **enum** (short for _enumeration_) is a type that can be **one of a few options**. Each option is called a **variant**.

```rust
enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

### Create and use a value

Use `EnumName::Variant`:

```rust
let dir = Direction::Left;
```

### Use `match` with an enum

`match` (see `control_flow.md`) works great with enums. Rust makes sure you handle **every** variant.

```rust
fn describe(dir: Direction) {
    match dir {
        Direction::Up => println!("going up"),
        Direction::Down => println!("going down"),
        Direction::Left => println!("going left"),
        Direction::Right => println!("going right"),
    }
}
```

If you forget one variant, the code will not compile. This helps you avoid bugs. You can use `_` for "all the others".

### Variants can hold data

This is what makes Rust enums powerful. Each variant can store its own data.

```rust
enum Shape {
    Circle(f64),             // radius
    Rect(f64, f64),          // width, height
    Point,                   // no data
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(r) => 3.14 * r * r,
        Shape::Rect(w, h) => w * h,
        Shape::Point => 0.0,
    }
}

fn main() {
    let c = Shape::Circle(2.0);
    let r = Shape::Rect(3.0, 4.0);

    println!("{}", area(&c));   // 12.56
    println!("{}", area(&r));   // 12
}
```

A variant can also have named fields, like a small struct:

```rust
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}
```

### `if let` for one variant

If you care about only one variant:

```rust
let shape = Shape::Circle(2.0);

if let Shape::Circle(r) = shape {
    println!("radius is {}", r);
}
```

### Print an enum

Just like a struct, add `#[derive(Debug)]`:

```rust
#[derive(Debug)]
enum Direction {
    Up,
    Down,
}

println!("{:?}", Direction::Up);   // Up
```

## 4. Impl on an enum

`impl` works on enums too:

```rust
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn action(&self) -> &str {
        match self {
            Light::Red => "stop",
            Light::Yellow => "wait",
            Light::Green => "go",
        }
    }
}

fn main() {
    let light = Light::Red;
    println!("{}", light.action());   // stop
}
```

## 5. Enums you already know: `Option` and `Result`

Rust's standard library uses enums for two very common cases.

### `Option`

A value that **may or may not exist**. (Rust has no `null`.)

```rust
enum Option<T> {
    Some(T),   // there is a value
    None,      // there is no value
}
```

You saw this in `hashmap.md`: `map.get("Ali")` returns `Some(90)` or `None`.

```rust
let x: Option<i32> = Some(5);
let y: Option<i32> = None;

match x {
    Some(n) => println!("got {}", n),
    None => println!("nothing"),
}
```

### `Result`

An operation that **can succeed or fail**.

```rust
enum Result<T, E> {
    Ok(T),     // success, with a value
    Err(E),    // failure, with an error
}
```

```rust
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    match divide(10, 2) {
        Ok(v) => println!("result: {}", v),    // result: 5
        Err(e) => println!("error: {}", e),
    }
}
```

> `Option` and `Result` are already defined for you. The code above only shows what they look like inside. Don't write it again in your own programs.

## 6. All together

```rust
#[derive(Debug)]
enum Level {
    Beginner,
    Advanced,
}

struct Student {
    name: String,
    level: Level,
}

impl Student {
    fn new(name: &str, level: Level) -> Self {
        Self {
            name: String::from(name),
            level,
        }
    }

    fn info(&self) -> String {
        format!("{} is {:?}", self.name, self.level)
    }
}

fn main() {
    let s = Student::new("Ali", Level::Beginner);
    println!("{}", s.info());   // Ali is Beginner
}
```

## Quick summary

| Tool          | Purpose                     | Example                          |
| ------------- | --------------------------- | -------------------------------- |
| `struct`      | group data (AND)            | `struct Person { name: String }` |
| `enum`        | choose one option (OR)      | `enum Light { Red, Green }`      |
| `impl`        | add functions to a type     | `impl Person { ... }`            |
| method        | has `self`, called with `.` | `p.area()`                       |
| associated fn | no `self`, called with `::` | `Rectangle::new(3, 4)`           |

- A struct has **fields**. Read them with `.`, and make the variable `mut` to change them.
- `impl` holds the **methods** and **associated functions** of a type.
- `&self` reads, `&mut self` changes, `self` takes ownership.
- An enum has **variants**, and each variant can hold data.
- `match` must handle all variants of an enum.
- `Option` (`Some` / `None`) and `Result` (`Ok` / `Err`) are enums.
- Add `#[derive(Debug)]` to print a struct or enum with `{:?}`.
