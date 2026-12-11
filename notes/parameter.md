# Functions: Parameters and Return Values

A **function** is a block of code with a name. You write it once and use it many times.

A function can:

- take **inputs** (called **parameters**),
- give back an **output** (called the **return value**).

## Example

```rust
pub fn add(a: i32, b: i32) -> i32 {
    return a + b;
}

pub fn double(n: i32) -> i32 {
    n * 2
}
```

Use them from `main`:

```rust
fn main() {
    let sum = add(3, 4);
    let twice = double(5);

    println!("{}", sum);   // 7
    println!("{}", twice); // 10
}
```

## Parts of a function

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

| Part            | Meaning                                              |
| --------------- | ---------------------------------------------------- |
| `pub`           | public: other files can use this function            |
| `fn`            | keyword to create a function                         |
| `add`           | the name of the function                             |
| `(a: i32, b: i32)` | the parameters, each with a name and a type       |
| `-> i32`        | the type of the value the function returns           |
| `{ ... }`       | the body (the code inside the function)              |

> Use `pub` only if you want to call the function from another file (see `import_modul.md`). Inside the same file, you can leave it out.

## 1. Parameters

Parameters are the **inputs** of a function. You write them inside `( )`.

```rust
fn greet(name: &str, age: i32) {
    println!("{} is {} years old", name, age);
}
```

Rules:

- Every parameter **must have a type**. Rust does not guess it here.
- Write them as `name: type`.
- Separate them with a comma `,`.
- The function can have zero parameters: `fn hello() { ... }`.

```rust
fn add(a: i32, b: i32) { ... }   // OK
// fn add(a, b) { ... }          // ERROR: types are missing
```

### Parameters vs arguments

- **Parameter**: the name in the function definition (`a` and `b`).
- **Argument**: the real value you give when you call the function (`3` and `4`).

```rust
fn add(a: i32, b: i32) -> i32 { a + b }   // a and b are parameters

add(3, 4);                                // 3 and 4 are arguments
```

The order matters. The first argument goes to the first parameter, the second to the second, and so on. The types must match too.

```rust
add(3, 4);        // OK
// add(3, "4");   // ERROR: "4" is not an i32
// add(3);        // ERROR: a parameter is missing
```

## 2. Return value

The **return type** is written after `->`. It tells Rust what kind of value comes out.

```rust
fn double(n: i32) -> i32 {
    n * 2
}
```

Here the function takes an `i32` and gives back an `i32`.

### Two ways to return a value

**Way 1: the last expression, with no semicolon (the Rust way)**

```rust
fn double(n: i32) -> i32 {
    n * 2
}
```

The last line has **no `;`**, so its value is returned automatically.

**Way 2: the `return` keyword**

```rust
fn add(a: i32, b: i32) -> i32 {
    return a + b;
}
```

Both ways give the same result. Most Rust programmers use Way 1 for the last line, because it is shorter.

### Use `return` for an early exit

`return` is useful when you want to leave the function before the end.

```rust
fn check_age(age: i32) -> &'static str {
    if age < 0 {
        return "incorrect number"; // leave here
    }

    "ok" // last line, returned normally
}
```

### Careful with the semicolon `;`

A semicolon turns an expression into a statement, which has **no value**.

```rust
fn double(n: i32) -> i32 {
    n * 2;   // ERROR: the `;` means nothing is returned
}
```

Rust says the function should return `i32`, but it returns `()` (nothing). The fix is to remove the `;`.

### Functions with no return value

If you don't write `->`, the function returns nothing. Rust calls this the **unit type** `()`.

```rust
fn say_hello() {
    println!("hello");
}
```

## 3. Returning more than one value

Use a **tuple** to return several values at once:

```rust
fn min_max(a: i32, b: i32) -> (i32, i32) {
    if a < b {
        (a, b)
    } else {
        (b, a)
    }
}

fn main() {
    let (small, big) = min_max(9, 2);
    println!("{} {}", small, big); // 2 9
}
```

## 4. Using the result

The returned value can be saved in a variable or used directly:

```rust
let sum = add(3, 4);                // save it
println!("{}", add(3, 4));          // use it directly
let total = add(double(2), 10);     // use it as an argument
println!("{}", total);              // 14
```

## Quick summary

- Parameters are the inputs: `name: type`, separated by commas.
- Every parameter needs a type.
- The return type goes after `->`.
- The last expression **without `;`** is returned.
- `return` can be used to exit early.
- No `->` means the function returns nothing (`()`).
- Use a tuple like `(i32, i32)` to return many values.
- Use `pub` if you want to call the function from another file.