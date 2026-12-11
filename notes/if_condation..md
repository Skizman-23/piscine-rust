# Control Flow: `if` and `match`

**Control flow** means choosing which code runs. Rust has two main ways to choose:

- `if` / `else if` / `else`: choose using a condition (true or false).
- `match`: choose by comparing one value with many options.

## Example

```rust
pub fn check() {
    let age = -6;

    if age > 0 && age < 10 {
        println!("tooo small");
    } else if age > 18 {
        println!("tooo big");
    } else if age < 0 {
        println!("incorrect number");
    } else {
        println!("that  correct age");
    }

    let y = 10;
    match y {
        2 => println!("no"),
        1 => println!("One"),
        10 => println!("Two"),
        _ => println!("Other"),
    };
}
```

**Output:**

```text
incorrect number
Two
```

## 1. `if`, `else if`, `else`

### Basic form

```rust
if condition {
    // runs if condition is true
} else if other_condition {
    // runs if the first is false and this one is true
} else {
    // runs if all conditions above are false
}
```

Rust checks the conditions **from top to bottom**. It runs the **first** block that is true and skips the rest.

### Rules

- The condition must be a `bool` (`true` or `false`).
- You do **not** need `()` around the condition.
- You **must** use `{ }` curly braces.

```rust
let n = 5;

if n > 3 {          // OK
    println!("big");
}

// if n { ... }     // ERROR: n is a number, not a bool
```

> In some languages, `0` means false and other numbers mean true. **Rust does not do this.** The condition must be a real `bool`.

### Comparison operators

These give a `bool` result.

| Operator | Meaning               | Example  | Result  |
| -------- | --------------------- | -------- | ------- |
| `==`     | equal to              | `5 == 5` | `true`  |
| `!=`     | not equal to          | `5 != 3` | `true`  |
| `>`      | greater than          | `5 > 3`  | `true`  |
| `<`      | less than             | `5 < 3`  | `false` |
| `>=`     | greater or equal      | `5 >= 5` | `true`  |
| `<=`     | less or equal         | `4 <= 3` | `false` |

### Logical operators

Use these to join conditions.

| Operator | Name | Meaning                          | Example           |
| -------- | ---- | -------------------------------- | ----------------- |
| `&&`     | AND  | true only if **both** are true   | `age > 0 && age < 10` |
| `\|\|`   | OR   | true if **at least one** is true | `age < 0 \|\| age > 100` |
| `!`      | NOT  | flips true to false              | `!is_student`     |

### How our example runs

`age` is `-6`.

| Step | Condition               | Result  |
| ---- | ----------------------- | ------- |
| 1    | `age > 0 && age < 10`   | `false` |
| 2    | `age > 18`              | `false` |
| 3    | `age < 0`               | `true`  |

Step 3 is true, so Rust prints `incorrect number` and skips the `else`.

### Which age gives which message?

| Age                | Message            |
| ------------------ | ------------------ |
| less than `0`      | `incorrect number` |
| `1` to `9`         | `tooo small`       |
| `0`, or `10` to `18` | `that  correct age` |
| more than `18`     | `tooo big`         |

### `if` can give a value

In Rust, `if` is an **expression**, so it can return a value. Both branches must have the **same type**.

```rust
let age = 20;
let text = if age >= 18 { "adult" } else { "child" };
println!("{}", text); // adult
```

Notice: no `;` after `"adult"` and `"child"`. Without a `;`, the value is returned.

## 2. `match`

`match` compares one value against several **patterns** (options). It runs the code of the first pattern that fits.

### Basic form

```rust
match value {
    pattern1 => code1,
    pattern2 => code2,
    _ => default_code,
}
```

Each line is called an **arm**: `pattern => code,`

### In our example

```rust
let y = 10;
match y {
    2 => println!("no"),
    1 => println!("One"),
    10 => println!("Two"),
    _ => println!("Other"),
};
```

- `y` is `10`, so the arm `10 => println!("Two")` runs.
- `_` means "anything else". It runs only if no other arm fits.

> Small note: in the example, the arm for `10` prints `"Two"`. The text does not have to match the number. Rust only prints what you wrote. It is just a bit confusing when reading.

### `match` must cover all cases

Rust forces you to handle **every** possible value. This is called being **exhaustive**.

```rust
let y = 3;
match y {
    1 => println!("One"),
    2 => println!("Two"),
    // ERROR: what about 3, 4, 5 ...?
}
```

The fix is to add `_` at the end:

```rust
match y {
    1 => println!("One"),
    2 => println!("Two"),
    _ => println!("Other"),
}
```

### More ways to write patterns

```rust
let n = 7;

match n {
    1 => println!("one"),
    2 | 3 => println!("two or three"),      // | means OR
    4..=9 => println!("between 4 and 9"),   // ..= is an inclusive range
    _ => println!("something else"),
}
```

| Pattern | Meaning                          |
| ------- | -------------------------------- |
| `5`     | exactly 5                        |
| `2 \| 3` | 2 or 3                          |
| `4..=9` | from 4 up to and including 9     |
| `_`     | anything else                    |

### Many lines in one arm

Use `{ }` when an arm needs more than one line:

```rust
match y {
    1 => {
        println!("first line");
        println!("second line");
    }
    _ => println!("Other"),
}
```

### `match` can give a value

Like `if`, `match` is an expression:

```rust
let y = 2;
let name = match y {
    1 => "One",
    2 => "Two",
    _ => "Other",
};
println!("{}", name); // Two
```

## `if` or `match`?

| Use `if` when...                          | Use `match` when...                      |
| ----------------------------------------- | ---------------------------------------- |
| you check true/false conditions           | you compare one value with many options  |
| you use `&&`, `\|\|`, `>`, `<`            | you have exact values or ranges          |
| you have only 1 or 2 choices              | you have many choices                    |

## Quick summary

- `if`, `else if`, `else` choose code using `bool` conditions.
- The condition must be a `bool`. Rust has no "truthy" numbers.
- Use `&&` (AND), `||` (OR), and `!` (NOT) to join conditions.
- `match` compares a value with patterns, using `pattern => code,`.
- `match` must cover all cases. Use `_` for "everything else".
- Both `if` and `match` can return a value.