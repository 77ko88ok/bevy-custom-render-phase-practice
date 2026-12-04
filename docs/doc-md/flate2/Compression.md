**flate2 > Compression**

# Module: Compression

## Contents

**Functions**

- [`new`](#new) - Creates a new description of the compression level with an explicitly

---

## flate2::Compression::new

*Function*

Creates a new description of the compression level with an explicitly
specified integer.

The integer here is typically on a scale of 0-9 where 0 means "no
compression" and 9 means "take as long as you'd like".

```rust
fn new(level: u32) -> Compression
```



