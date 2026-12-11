# Importing a file (module) in `main.rs`

If you want to import a file in `main.rs`, we use something like this.

## Example

Suppose we have two files, `main.rs` and `test.rs`.

In `test.rs`:

```rust
pub fn min() {
    println!("hello");
}

pub fn max() {
    println!("world");
}
```

In `main.rs`:

```rust
mod test; // name of the file: test.rs

fn main() {
    test::min(); // file name::function in that file
    test::max();
}
```

`::` is the path separator.