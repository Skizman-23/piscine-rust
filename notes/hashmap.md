# HashMap

A **HashMap** stores data as **key-value pairs**.

- The **key** is like a name or label.
- The **value** is the data you store for that key.
- You use the key to find the value quickly.

Think of a phone book: the name is the key, and the phone number is the value.

| Key (name) | Value (score) |
| ---------- | ------------- |
| `"Ali"`    | `90`          |
| `"Sara"`   | `85`          |
| `"Omar"`   | `70`          |

## Import it first

`HashMap` is not available by default. You must import it:

```rust
use std::collections::HashMap;
```

## Example

```rust
use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();

    scores.insert(String::from("Ali"), 90);
    scores.insert(String::from("Sara"), 85);

    println!("{:?}", scores.get("Ali"));    // Some(90)
    println!("{:?}", scores.get("Nobody")); // None
}
```

- `HashMap<String, i32>` means: keys are `String`, values are `i32`.
- `mut` is needed because we change the map (see `data_types.md`).
- `{:?}` is the debug print. It can print `Option` values like `Some(90)`.

## 1. Create a HashMap

### Empty map

```rust
let mut map: HashMap<String, i32> = HashMap::new();
```

### Map with starting values

```rust
let scores = HashMap::from([
    ("Ali", 90),
    ("Sara", 85),
]);
```

Rust guesses the types here: `HashMap<&str, i32>`.

## 2. Add values: `insert`

```rust
let mut scores = HashMap::new();

scores.insert("Ali", 90);
scores.insert("Sara", 85);
```

If the key **already exists**, `insert` **replaces** the old value:

```rust
scores.insert("Ali", 90);
scores.insert("Ali", 100);   // Ali is now 100
```

## 3. Read values: `get`

`get` does not return the value directly. It returns an `Option`:

- `Some(value)` if the key exists.
- `None` if the key does not exist.

This is safe, because the program will not crash if the key is missing.

### With `match`

```rust
match scores.get("Ali") {
    Some(score) => println!("Ali has {}", score),
    None => println!("Ali not found"),
}
```

### With `if let`

Shorter, when you only care about the `Some` case:

```rust
if let Some(score) = scores.get("Ali") {
    println!("Ali has {}", score);
}
```

### With a default value

```rust
let score = scores.get("Nobody").copied().unwrap_or(0);
println!("{}", score);   // 0
```

- `.copied()` turns `Option<&i32>` into `Option<i32>`.
- `.unwrap_or(0)` gives `0` if there is no value.

### With `[ ]` (be careful)

```rust
println!("{}", scores["Ali"]);       // 90
// println!("{}", scores["Nobody"]); // PANIC: the program crashes
```

`[ ]` crashes if the key is missing. Prefer `get`.

## 4. Check, remove, and count

```rust
scores.contains_key("Ali");   // true or false
scores.remove("Ali");         // remove the pair
scores.len();                 // how many pairs
scores.is_empty();            // true if there are no pairs
```

## 5. Change a value

### With `get_mut`

```rust
if let Some(score) = scores.get_mut("Sara") {
    *score += 5;              // 85 -> 90
}
```

`get_mut` gives a mutable reference (`&mut`, see `ownership_borrowing.md`). The `*` means "go to the value behind the reference".

### With `insert`

```rust
scores.insert("Sara", 95);    // replace the value
```

## 6. The `entry` method

`entry` checks if a key exists. This helps when you want to add a value **only if the key is missing**.

```rust
scores.entry("Omar").or_insert(70);   // adds Omar only if he is not there
scores.entry("Ali").or_insert(0);     // Ali exists, so nothing changes
```

### Example: count words

```rust
use std::collections::HashMap;

fn main() {
    let text = "hello world hello";
    let mut counts: HashMap<&str, i32> = HashMap::new();

    for word in text.split_whitespace() {
        let count = counts.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{:?}", counts);   // {"hello": 2, "world": 1}  (order can change)
}
```

How it works:

1. `entry(word)` looks for the word.
2. `or_insert(0)` adds the word with `0` if it is missing. It returns a `&mut` to the value.
3. `*count += 1` adds one to that value.

## 7. Loop over a HashMap

```rust
for (name, score) in &scores {
    println!("{} -> {}", name, score);
}
```

- `&scores` borrows the map, so we can still use it after the loop.
- Each item is a pair `(key, value)`.

> The order is **not guaranteed**. It can be different each time you run the program.

## 8. Ownership and HashMap

- Values that are copied (`i32`, `f64`, `bool`, `char`) are copied into the map.
- `String` keys and values are **moved** into the map. The map becomes the owner.

```rust
let name = String::from("Ali");
let mut scores = HashMap::new();

scores.insert(name, 90);      // name is moved into the map

// println!("{}", name);      // ERROR: name was moved
```

If you still need `name`, use `name.clone()` or use `&str` keys.

## 9. Rules

- All keys must have the **same type**. All values must have the **same type**.
- Each key is **unique**. One key has only one value.
- The key type must support hashing and equality. `String`, `&str`, integers, `char`, and `bool` all work. `f64` does **not** work as a key.
- A HashMap has **no order**.

## Quick summary

| Task                 | Code                                   |
| -------------------- | -------------------------------------- |
| Import               | `use std::collections::HashMap;`       |
| Create               | `HashMap::new()`                       |
| Add or replace       | `map.insert(key, value)`               |
| Read (safe)          | `map.get(&key)` returns `Option`       |
| Check key            | `map.contains_key(&key)`               |
| Remove               | `map.remove(&key)`                     |
| Change               | `map.get_mut(&key)`                    |
| Add if missing       | `map.entry(key).or_insert(value)`      |
| Loop                 | `for (k, v) in &map { ... }`           |
| Size                 | `map.len()`                            |

- A HashMap stores **key-value pairs**.
- `get` returns `Option`, so a missing key is safe.
- `insert` on an existing key replaces the value.
- `entry().or_insert()` is great for counting.
- The order of a HashMap is not fixed.