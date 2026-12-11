# Traits

A **trait** is a group of functions (methods) that describes a **shared behavior**. Many different types (`struct` or `enum`) can use the same trait.

In other words:

- The trait says **what** a type must do. It only has the function names, inputs, and outputs, not the real code.
- Each struct that uses the trait says **how** it does it, in its own way.

If you know other languages: a trait is similar to an **interface**.

Example idea: a `Dog` and a `Cat` are different types, but both can **make a sound**. The trait says "you must have a `sound` function", and each animal writes its own version.

## 1. Define a trait

Use the keyword `trait`. Write the function signatures and end them with `;`.

```rust
trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
}
```

- `Animal` is the trait name.
- `fn name(&self) -> String;` has no body. It only says "any type with this trait must have this function".

## 2. Implement a trait for a type

Use `impl TraitName for TypeName`. (Normal `impl` is in `struct_impl_enum.md`.)

```rust
struct Dog {
    name: String,
}

struct Cat {
    name: String,
}

impl Animal for Dog {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn sound(&self) -> String {
        String::from("Woof")
    }
}

impl Animal for Cat {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn sound(&self) -> String {
        String::from("Meow")
    }
}
```

Both types have the same functions (`name` and `sound`), but each one has its **own code**.

### Use it

```rust
fn main() {
    let dog = Dog { name: String::from("Rex") };
    let cat = Cat { name: String::from("Luna") };

    println!("{} says {}", dog.name(), dog.sound());   // Rex says Woof
    println!("{} says {}", cat.name(), cat.sound());   // Luna says Meow
}
```

### Rules

- You must write **all** the functions of the trait (except the ones that have a default, see below).
- The names, parameters, and return types must **match** the trait.

## 3. Default methods

A trait can include a function **with real code**. Types can use it as is, or replace it with their own.

```rust
trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;

    // default method
    fn speak(&self) {
        println!("{} says {}", self.name(), self.sound());
    }
}
```

Now `Dog` and `Cat` get `speak()` for free:

```rust
dog.speak();   // Rex says Woof
cat.speak();   // Luna says Meow
```

To replace the default, write the function again inside `impl`:

```rust
impl Animal for Dog {
    fn name(&self) -> String { self.name.clone() }
    fn sound(&self) -> String { String::from("Woof") }

    fn speak(&self) {
        println!("{} barks loudly!", self.name);   // own version
    }
}
```

## 4. Traits as function parameters

You can write one function that works with **any type that has the trait**.

### With `impl Trait`

```rust
fn introduce(animal: &impl Animal) {
    println!("{} says {}", animal.name(), animal.sound());
}

fn main() {
    let dog = Dog { name: String::from("Rex") };
    let cat = Cat { name: String::from("Luna") };

    introduce(&dog);   // Rex says Woof
    introduce(&cat);   // Luna says Meow
}
```

Read it as: "`animal` is a reference to **anything that implements `Animal`**".

### With a trait bound (generics)

This is the same thing, with a different way of writing it:

```rust
fn introduce<T: Animal>(animal: &T) {
    println!("{} says {}", animal.name(), animal.sound());
}
```

`T: Animal` means "`T` can be any type, as long as it implements `Animal`".

If you try to pass a type that does **not** implement the trait, the code will not compile:

```rust
struct Car;

// introduce(&Car);   // ERROR: Car does not implement Animal
```

## 5. Different types in one list: `dyn`

A `Vec` can only hold **one type**. To keep a `Dog` and a `Cat` in the same `Vec`, use `Box<dyn Animal>`.

```rust
fn main() {
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog { name: String::from("Rex") }),
        Box::new(Cat { name: String::from("Luna") }),
    ];

    for animal in animals.iter() {
        animal.speak();
    }
}
```

Output:

```text
Rex says Woof
Luna says Meow
```

- `dyn Animal` means "some type that implements `Animal`, decided while the program runs".
- `Box` is a pointer that stores the value on the heap. It is needed because `Dog` and `Cat` can have different sizes.

> At the start, `&impl Trait` or `<T: Trait>` is enough. Use `dyn` when you really need a list of mixed types.

## 6. Traits you already use

Many things in Rust are traits from the standard library.

### `#[derive(...)]`

When you write `#[derive(Debug)]` (see `struct_impl_enum.md`), Rust writes the trait code for you.

| Trait       | What it gives you                   | Example                   |
| ----------- | ----------------------------------- | ------------------------- |
| `Debug`     | print with `{:?}`                   | `println!("{:?}", p)`     |
| `Clone`     | make a copy with `.clone()`         | `let b = a.clone();`      |
| `Copy`      | copy automatically (no move)        | like `i32`                |
| `PartialEq` | compare with `==` and `!=`          | `a == b`                  |

```rust
#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a.clone();

    println!("{:?}", a);     // Point { x: 1, y: 2 }
    println!("{}", a == b);  // true
}
```

### `Display`

`Display` is the trait behind `{}` in `println!`. For your own types, you write it yourself:

```rust
use std::fmt;

struct Person {
    name: String,
    age: i32,
}

impl fmt::Display for Person {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} ({} years old)", self.name, self.age)
    }
}

fn main() {
    let p = Person { name: String::from("Ali"), age: 20 };
    println!("{}", p);   // Ali (20 years old)
}
```

Now `{}` works with `Person`, because it implements `Display`.

## Struct vs trait vs impl

| Word     | Role                                                 |
| -------- | ---------------------------------------------------- |
| `struct` | the **data** (what a thing has)                      |
| `trait`  | the **promise** (what a thing can do)                |
| `impl`   | the **code** that keeps the promise                  |

## Quick summary

- A trait defines **shared behavior**: only function names, inputs, and outputs.
- Define it with `trait Name { fn f(&self); }`.
- Implement it with `impl Name for Type { ... }`.
- Each type writes **its own code** for the functions.
- A trait can have **default methods**, which a type can keep or replace.
- Use `&impl Trait` or `<T: Trait>` to accept any type with that trait.
- Use `Box<dyn Trait>` to keep different types in one `Vec`.
- `Debug`, `Clone`, `PartialEq`, and `Display` are traits from the standard library.
- If a type does not implement the trait, Rust will not let you use it where that trait is needed.