# Modules and Paths: `mod`, `crate`, `super`, `self`

As your program grows, you split it into **modules**. A module is a **named box** that holds functions, structs, enums, and even other modules.

This note explains:

- `mod`: create a module.
- `pub`: make something visible outside its module.
- `crate`, `super`, `self`: **paths** that tell Rust where to find things.
- The family: **parent** (father), **child**, and **sibling**.

> For the basic idea of importing a file, see `import_modul.md`.

## 1. The module family tree

Modules form a **tree**, like a family:

```text
crate (the root: main.rs)
└── parent
    ├── child_a      <- sibling of child_b
    └── child_b      <- sibling of child_a
```

| Word        | Meaning                                          | In the tree above                |
| ----------- | ------------------------------------------------ | -------------------------------- |
| **crate**   | the **root** of the whole project                | `main.rs`                        |
| **parent**  | the module that **contains** another module      | `parent` is the parent of `child_a` |
| **child**   | a module **inside** another module              | `child_a` is a child of `parent` |
| **sibling** | modules with the **same parent**                 | `child_a` and `child_b`          |

A **crate** is one Rust project (a program or a library). The crate root is `main.rs` for a program, or `lib.rs` for a library.

## 2. `mod`: create a module

### Inline (inside the same file)

```rust
mod kitchen {
    pub fn cook() {
        println!("cooking");
    }
}

fn main() {
    kitchen::cook();   // module::function
}
```

### In another file

```rust
// main.rs
mod kitchen;           // Rust looks for kitchen.rs

fn main() {
    kitchen::cook();
}
```

```rust
// kitchen.rs
pub fn cook() {
    println!("cooking");
}
```

`mod kitchen;` (with `;`) means "load the module from the file `kitchen.rs`".

### Modules inside modules (in files)

```text
src/
├── main.rs
├── garden.rs
└── garden/
    └── vegetables.rs
```

```rust
// main.rs
mod garden;

fn main() {
    garden::vegetables::plant();
}
```

```rust
// garden.rs
pub mod vegetables;    // loads garden/vegetables.rs
```

```rust
// garden/vegetables.rs
pub fn plant() {
    println!("planting");
}
```

Important:

- A file is **not** used just because it exists. You must declare it with `mod name;` in its **parent**.
- The parent of `garden` is `main.rs`, and the parent of `vegetables` is `garden.rs`.

## 3. `pub`: public and private

In Rust, everything is **private by default**. Use `pub` to make it visible outside.

```rust
mod a {
    fn secret() {}          // private
    pub fn open() {}        // public
}

fn main() {
    a::open();              // OK
    // a::secret();         // ERROR: function `secret` is private
}
```

The visibility rule:

| Who wants to look...                      | Can it see private items?       |
| ----------------------------------------- | ------------------------------- |
| **child** looks at **parent**'s items     | **yes**                         |
| **parent** looks at **child**'s items     | **no** (needs `pub`)            |
| **sibling** looks at **sibling**'s items  | **no** (needs `pub`)            |

Easy way to remember: **a child can see up, but nobody can see into a private room.**

Also remember:

- A module itself is private too. For other modules to reach `child_a`, write `pub mod child_a`.
- Struct **fields** are private by default, even if the struct is `pub`. Write `pub` before each field you want to open.
- All **variants** of a `pub enum` are public automatically.

Other forms of `pub` (for later):

| Form          | Visible to...                         |
| ------------- | ------------------------------------- |
| `pub`         | everyone                              |
| `pub(crate)`  | everything inside this crate only     |
| `pub(super)`  | the parent module only                |

## 4. Paths: `crate`, `self`, `super`

A **path** tells Rust where something is, using `::` as the separator.

| Keyword   | Meaning                         | Think of it as...         |
| --------- | ------------------------------- | ------------------------- |
| `crate::` | start from the **root**         | the full address          |
| `self::`  | the **current** module          | "here"                    |
| `super::` | the **parent** module           | "one step up" (`cd ..`)   |

### Absolute path: starts with `crate`

Always starts from the root, so it is the same from anywhere.

```rust
crate::parent::child_a::hello();
```

### Relative path: starts from the current module

```rust
self::helper();          // in this module
super::parent_fn();      // in the parent module
child_a::hello();        // a child of the current module
```

### Going up more than one level

You can chain `super`:

```rust
super::super::grandparent_fn();   // parent of the parent
```

## 5. Full example: parent, child, sibling

```rust
fn root_fn() {
    println!("root");
}

mod parent {
    fn parent_secret() {
        println!("parent secret");
    }

    pub fn parent_fn() {
        println!("parent");
    }

    pub mod child_a {
        pub fn hello() {
            println!("child_a");
            super::parent_fn();        // go up to the parent
            super::parent_secret();    // OK: a child can see parent's private items
            crate::root_fn();          // absolute path from the root
        }
    }

    pub mod child_b {
        pub fn hello() {
            println!("child_b");
            super::child_a::hello();   // reach the sibling through the parent
        }
    }
}

fn main() {
    parent::child_b::hello();
}
```

**Output:**

```text
child_b
child_a
parent
parent secret
root
```

How `child_b` reaches its sibling `child_a`:

1. `super::` goes **up** to the parent (`parent`).
2. `child_a::` goes **down** into the sibling.
3. `hello()` calls the function (it must be `pub`).

So to reach a sibling: **go up with `super`, then down to the sibling.**

| I want to reach...            | Path                             |
| ----------------------------- | -------------------------------- |
| my parent's function          | `super::function()`              |
| my sibling's function         | `super::sibling::function()`     |
| the root's function           | `crate::function()`              |
| my own child's function       | `child::function()`              |
| a function in my own module   | `function()` or `self::function()` |

## 6. `use`: shorter paths

Writing the full path every time is long. `use` brings a name into scope.

```rust
mod parent {
    pub mod child_a {
        pub fn hello() {
            println!("child_a");
        }
    }
}

use crate::parent::child_a;

fn main() {
    child_a::hello();   // shorter
}
```

You can also bring in the function itself:

```rust
use crate::parent::child_a::hello;

fn main() {
    hello();
}
```

### Useful forms

```rust
use crate::parent::child_a::hello as hello_a;   // rename with `as`

use crate::parent::{child_a, child_b};          // many items at once

use super::parent_fn;                           // from the parent module

use super::*;                                   // everything public from the parent
```

`use super::*;` is common inside test modules. The `*` is called the glob.

> `use` only brings a name into scope. It does **not** make a private item public.

## Quick summary

- `mod name { ... }` creates a module in the same file. `mod name;` loads it from `name.rs`.
- The **parent** must declare its children with `mod`.
- Everything is **private by default**. Use `pub` to open it.
- A **child can see its parent's private items**. A parent and siblings can only see `pub` items.
- `crate::` = from the **root** (absolute path).
- `self::` = the **current** module.
- `super::` = the **parent** module. Use `super::super::` for the grandparent.
- To reach a **sibling**: `super::sibling::item`.
- `use` makes long paths shorter. `as` renames, `{a, b}` groups, `*` brings everything.